//! modern/vk_scene_level.cpp in Rust: the level draw list in Vulkan. Follows the C++ (which follows
//! levelrender_draw_list_opengl, game/levelrender.cpp 0x491500) line by line: the same lighting, colours, texture
//! coordinates, clipping, batches and state calls, in the OpenGL list's own client arrays (levelrender.cpp's globals); each
//! glDrawArrays / glDrawElements becomes a draw of the vertices it reads, converted at the moment of the draw.
//!
//! Float semantics as the C++ (-ffp-eval-method=double): see the helpers below; the C++ helpers the C++ calls out of line
//! (vector3::rotate, gr_check_normal_facing, gr_scale_by_far_clip, levelrender_face_vertex_colors, _sum_point_lights,
//! _wave_lobj) are called here too, by their C++ names.
use super::draw::{self, PRIM_TRIANGLES};
use super::ffi::*;
use super::pixel_light::{self, Kind};
use super::pure;
use super::tcache;
use crate::glue::cvtt;
use super::shared::VkVertex;
use core::ffi::c_void;
use core::ptr::{addr_of, addr_of_mut, null_mut};

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

// The OpenGL list's function-local statics (vk_scene_level.cpp keeps its own pair, as here).
static mut PROJ: [V3; LEVELRENDER_MAX_VERTS] = [V3 { x: 0.0, y: 0.0, z: 0.0 }; LEVELRENDER_MAX_VERTS];
static mut COLORS: [V3; LEVELRENDER_MAX_VERTS] = [V3 { x: 0.0, y: 0.0, z: 0.0 }; LEVELRENDER_MAX_VERTS];

// The client arrays to vk_vertex.
static mut VERTS: [VkVertex; LEVELRENDER_MAX_INDICES] =
    [VkVertex { x: 0.0, y: 0.0, z: 0.0, color: 0, uv0: [0.0; 4], uv1: [0.0; 4] }; LEVELRENDER_MAX_INDICES];
static mut IDX: [u16; LEVELRENDER_MAX_INDICES] = [0; LEVELRENDER_MAX_INDICES];
static mut FIRST: [u16; LEVELRENDER_MAX_INDICES] = [0; LEVELRENDER_MAX_INDICES];
static mut STAMP: [u32; 65536] = [0; 65536];
static mut SLOT: [u16; 65536] = [0; 65536];
static mut GEN: u32 = 0;

// [Display] PixelLight: the place and normal of each element of the client arrays, whether the additive pass takes the light's red for all three
// parts there, and the vertices as drawn then.
static mut PLACES: [[V3; 2]; LEVELRENDER_MAX_POLY_VERTS] = [[V3 { x: 0.0, y: 0.0, z: 0.0 }; 2]; LEVELRENDER_MAX_POLY_VERTS];
static mut GREY: [bool; LEVELRENDER_MAX_POLY_VERTS] = [false; LEVELRENDER_MAX_POLY_VERTS];
static mut PIXEL_VERTS: [pixel_light::Vertex; LEVELRENDER_MAX_INDICES] = [pixel_light::Vertex::NONE; LEVELRENDER_MAX_INDICES];

/// One element of the client arrays. Stage 1's coordinates only for the two-texture draws; zeros otherwise.
#[inline(always)]
unsafe fn level_vertex(i: usize, stage1: bool) -> VkVertex {
    let p = (*addr_of!(levelrender_gl_vertex_array))[i];
    VkVertex {
        x: p.x,
        y: p.y,
        z: p.z,
        color: pure::level_color((*addr_of!(levelrender_gl_color_array))[i]),
        uv0: (*addr_of!(levelrender_gl_texcoords0))[i],
        uv1: if stage1 { (*addr_of!(levelrender_gl_texcoords1))[i] } else { [0.0; 4] },
    }
}

/// `level_vertex` for the light per pixel; `Kind::Plain` is the pass of the texture and the lightmap.
#[inline(always)]
unsafe fn pixel_vertex(i: usize, kind: Kind) -> pixel_light::Vertex {
    let v = level_vertex(i, true);
    let [place, normal] = (*addr_of!(PLACES))[i];
    let place = if kind == Kind::Plain { V3 { x: v.uv1[0], y: v.uv1[1], z: v.uv1[3] } } else { place };
    let color = if kind == Kind::LevelAdd { (v.color & 0xff00_0000) | if (*addr_of!(GREY))[i] { 0xff } else { 0 } } else { v.color };
    pixel_light::Vertex { x: v.x, y: v.y, z: v.z, color, uv0: [v.uv0[0], v.uv0[1], v.uv0[3]], place, normal }
}

/// The attached lights in the object's space into the draw's block. False: the setting is off.
unsafe fn pixel_lights(l: *const Lobj, num_lights: u32, lights: *mut *mut c_void) -> bool {
    if !pixel_light::on() {
        return false;
    }
    let b = pixel_light::start(Kind::Level, [0.0; 3]);
    for i in 0..num_lights as usize {
        let a = &**(lights.add(i) as *mut *mut crate::levelrender::Light);
        let k = a.intensity * 0.75; // levelrender_sum_point_lights' factor
        // no range: full at every distance
        let (inner, outer) = if a.has_range != 0 { (a.range_near, a.range_far) } else { (1e18, 2e18) };
        if !b.push(&pixel_light::Light { pos: a.pos, inner, outer, rgb: [a.r * k, a.g * k, a.b * k], spot: None }) {
            return false;
        }
    }
    let (m, p) = (&(*l).orient, (*l).pos);
    b.world([[m.r.x, m.u.x, m.f.x, p.x], [m.r.y, m.u.y, m.f.y, p.y], [m.r.z, m.u.z, m.f.z, p.z]]);
    true
}

/// The mesh's vertex that vertex i has its place and light from.
#[inline(always)]
unsafe fn first_of(mesh: *const Geometry, i: usize) -> usize {
    let mut i = i as isize;
    loop {
        let d = *(*mesh).vertex_dup.offset(i) as isize;
        if d <= 0 {
            return i as usize;
        }
        i -= d;
    }
}
/// Place and normal of a corner of a clipped face: a corner of its own, or a new one between them.
unsafe fn clipped_place(mesh: *const Geometry, verts: *const V3, view: *const V3, face: *const Face, gv: *const GrVertex) -> [V3; 2] {
    let v = |k: usize| unsafe { (*face).v[k] as usize };
    let of = |i: usize| unsafe {
        let j = first_of(mesh, i);
        [*verts.add(j), *(*mesh).normals.add(j)]
    };
    if (*gv).flags & 4 == 0 {
        return of(v((*gv).index as usize));
    }
    let k = pixel_light::weights(*view.add(v(0)), *view.add(v(1)), *view.add(v(2)), (*gv).p);
    let (a, b, c) = (of(v(0)), of(v(1)), of(v(2)));
    [pixel_light::blend(k, a[0], b[0], c[0]), pixel_light::blend(k, a[1], b[1], c[1])]
}

/// glDrawArrays with the light per pixel (or without, by the same shaders: the passes of a face must meet at the same depth).
unsafe fn draw_arrays_pixel(start: i32, n: i32, kind: Kind) {
    let n = n.min(LEVELRENDER_MAX_INDICES as i32);
    if n <= 0 {
        return;
    }
    let verts = addr_of_mut!(PIXEL_VERTS) as *mut pixel_light::Vertex;
    let idx = addr_of_mut!(IDX) as *mut u16;
    for i in 0..n as usize {
        *verts.add(i) = pixel_vertex(start as usize + i, kind);
        *idx.add(i) = i as u16;
    }
    pixel_light::triangles(verts, n, idx, n, kind);
}
/// A batch of lightmapped faces: the texture with the lightmap, then, where a light reaches, the light added.
unsafe fn draw_batch(start: i32, n: i32, light: bool, pixel: bool) {
    if LAMP {
        lamp(start as usize..(start + n) as usize, true);
    }
    if pixel {
        draw_arrays_pixel(start, n, Kind::Plain);
    } else {
        draw_arrays(start, n, true);
    }
    if light {
        draw::set_mode(gr_mode_level_alpha_add);
        if pixel {
            draw_arrays_pixel(start, n, Kind::LevelAdd);
        } else {
            draw_arrays(start, n, false);
        }
        draw::set_mode(gr_mode_lightmap_multitexture);
    }
}

/// [Display] Glow: the object being drawn is a lamp (flag 8, the game draws a halo at it).
static mut LAMP: bool = false;
/// The corners `at`, white: the lightmap of a lamp is not kept, and without a light on it nothing wrote their colours.
unsafe fn lamp(at: impl Iterator<Item = usize>, white: bool) {
    crate::glow::lamp(at.map(|i| {
        let v = level_vertex(i, false);
        VkVertex { color: if white { v.color | 0x00ff_ffff } else { v.color }, ..v }
    }));
}

/// glDrawArrays(GL_TRIANGLES, start, n).
unsafe fn draw_arrays(start: i32, n: i32, stage1: bool) {
    if n <= 0 {
        return;
    }
    let n = if n as usize > LEVELRENDER_MAX_INDICES { LEVELRENDER_MAX_INDICES as i32 } else { n };
    let verts = addr_of_mut!(VERTS) as *mut VkVertex;
    let idx = addr_of_mut!(IDX) as *mut u16;
    for i in 0..n as usize {
        *verts.add(i) = level_vertex(start as usize + i, stage1);
        *idx.add(i) = i as u16;
    }
    draw::draw(PRIM_TRIANGLES, verts, n, idx, n);
}

/// glDrawElements(GL_TRIANGLES, n, GL_UNSIGNED_SHORT, idx): only the elements the indices name are converted.
unsafe fn draw_elements(src: *const u16, n: i32, pixel: bool) {
    if n <= 0 {
        return;
    }
    let n = if n as usize > LEVELRENDER_MAX_INDICES { LEVELRENDER_MAX_INDICES } else { n as usize };
    if LAMP {
        lamp(core::slice::from_raw_parts(src, n).iter().map(|&i| i as usize), false);
    }
    GEN = GEN.wrapping_add(1);
    if GEN == 0 {
        (*addr_of_mut!(STAMP)).fill(0);
        GEN = 1;
    }
    let nv = pure::renumber(
        core::slice::from_raw_parts(src, n),
        &mut *addr_of_mut!(STAMP),
        &mut *addr_of_mut!(SLOT),
        GEN,
        &mut (*addr_of_mut!(IDX))[..n],
        &mut *addr_of_mut!(FIRST),
    );
    if pixel {
        let verts = addr_of_mut!(PIXEL_VERTS) as *mut pixel_light::Vertex;
        for s in 0..nv {
            *verts.add(s) = pixel_vertex((*addr_of!(FIRST))[s] as usize, Kind::Level);
        }
        pixel_light::triangles(verts, nv as i32, addr_of!(IDX) as *const u16, n as i32, Kind::Level);
        return;
    }
    let verts = addr_of_mut!(VERTS) as *mut VkVertex;
    for s in 0..nv {
        *verts.add(s) = level_vertex((*addr_of!(FIRST))[s] as usize, false);
    }
    draw::draw(PRIM_TRIANGLES, verts, nv as i32, addr_of!(IDX) as *const u16, n as i32);
}

/// The view, projection and fog of one draw list.
struct View {
    pos: V3,
    m: *const Mat,
    xmul: f32,
    ymul: f32,
    ox: i32,
    oy: i32,
    far_enabled: bool,
    far_z: f32,
    fog_near: f32,
    fog_far: f32,
    fog_inv: f32,
    alpha: i32,
}
impl View {
    /// LEVELRENDER_CODE_POINT.
    #[inline(always)]
    fn code(&self, p: V3) -> u8 {
        let mut c = 0u8;
        if p.x > p.z {
            c = 4;
        }
        if p.y > p.z {
            c |= 0x10;
        }
        if -p.z > p.x {
            c |= 2;
        }
        if -p.z > p.y {
            c |= 8;
        }
        if p.z <= 0.0 {
            c |= 0x20;
        }
        if self.far_enabled && p.z > self.far_z {
            c |= 1;
        }
        c
    }
    /// `verts[i] - gr_view_pos` then vector3::rotate (the C++ function).
    #[inline(always)]
    unsafe fn to_view(&self, p: V3) -> V3 {
        let mut v = V3 { x: p.x - self.pos.x, y: p.y - self.pos.y, z: p.z - self.pos.z };
        vector3_rotate(&mut v, self.m);
        v
    }
    /// LEVELRENDER_PROJECT_XY.
    #[inline(always)]
    fn project(&self, p: &mut V3, k: f32) {
        p.x = ((w(k) * w(p.x) + 1.0) * w(self.xmul) + self.ox as f64) as f32;
        p.y = ((1.0 - w(k) * w(p.y)) * w(self.ymul) + self.oy as f64) as f32;
    }
    /// LEVELRENDER_FOG_ALPHA.
    #[inline(always)]
    fn fog_alpha(&self, z: f32) -> u8 {
        if z > self.fog_near {
            let k = ((w(self.fog_far) - w(z)) * w(self.fog_inv)) as f32; // float_max's argument
            let k = if 0.0 > k { 0.0 } else { k };
            cvtt(self.alpha as f64 * w(k)) as u8
        } else {
            self.alpha as u8
        }
    }
}
/// LEVELRENDER_FAR_FADE: 1.0f / (z - gr_scale_by_far_clip(0.1f)).
#[inline(always)]
unsafe fn far_fade(z: f32) -> f32 {
    (1.0 / (w(z) - w(gr_scale_by_far_clip(0.1)))) as f32
}
/// levelrender_depth.
#[inline(always)]
unsafe fn depth(k: f32) -> f32 {
    let z = (w(gr_depth_scale) * w(k) * w(Gr_3d_zmult)) as f32;
    if Gr_3d_zmax < z {
        Gr_3d_zmax
    } else {
        z
    }
}
#[inline(always)]
unsafe fn rgb_at(rgb: *const u8, i: usize) -> [u8; 3] {
    [*rgb.add(i * 3), *rgb.add(i * 3 + 1), *rgb.add(i * 3 + 2)]
}

/// levelrender_draw_list_opengl in Vulkan.
pub unsafe fn draw_list(l: *const Lobj, alpha: i32, num_lights: u32, lights: *mut *mut c_void) {
    let mesh = (*l).mesh;
    let far_fade_on = (*l).flags & 0x200400 != 0;
    LAMP = crate::glow::taking() && (*l).flags & 8 != 0;
    let verts: *const V3 = if (*l).flags & 0x20 != 0 {
        let out = addr_of_mut!(levelrender_wave_vertices) as *mut V3;
        levelrender_wave_lobj(l, out);
        out
    } else {
        (*mesh).vertices
    };
    let gs = &*addr_of!(gr_screen);
    let (fog_near, fog_far) = if (*mesh).radius <= Small_mesh_threshold {
        (gs.fog_alpha_near, gs.fog_alpha_far)
    } else {
        (gs.fog_vertex_near, gs.fog_vertex_far)
    };
    let vw = View {
        pos: gr_view_pos,
        m: addr_of!(gr_view_matrix),
        xmul: gr_projection_xmul,
        ymul: gr_projection_ymul,
        ox: gs.offset_x,
        oy: gs.offset_y,
        far_enabled: gr_far_clip_enabled,
        far_z: gr_far_clip_z,
        fog_near,
        fog_far,
        fog_inv: gs.fog_alpha_inv_range,
        alpha,
    };
    let lit = num_lights != 0;
    let pixel = lit && gs.tint_enabled == 0 && pixel_lights(l, num_lights, lights);
    let places = addr_of_mut!(PLACES) as *mut [V3; 2];
    let grey = addr_of_mut!(GREY) as *mut bool;
    let view = addr_of_mut!(levelrender_view_verts) as *mut V3;
    let codes = addr_of_mut!(levelrender_gl_vert_lit) as *mut u8;
    let point = addr_of_mut!(levelrender_gl_vert_point_light) as *mut u8;
    let proj = addr_of_mut!(PROJ) as *mut V3;
    let colors = addr_of_mut!(COLORS) as *mut V3;
    let pos = addr_of_mut!(levelrender_gl_vertex_array) as *mut V3;
    let rgba = addr_of_mut!(levelrender_gl_color_array) as *mut [u8; 4];
    let tc0 = addr_of_mut!(levelrender_gl_texcoords0) as *mut [f32; 4];
    let tc1 = addr_of_mut!(levelrender_gl_texcoords1) as *mut [f32; 4];
    let (mut u_scale, mut v_scale) = (0.0f32, 0.0f32);
    let mut n: i32 = 0;
    let (mut vbase, mut face_base) = (0isize, 0isize);
    let mut clip: *mut *mut GrVertex = null_mut();
    let tex_bms = level_s3d.texture_bms;
    let face_bms = level_s3d.face_bitmaps;
    let fans = addr_of!(levelrender_fan_tables) as *const *const i32;

    // Lightmapped: batches of triangles, drawn when the lightmap changes, before 4000 vertices, and after each group;
    // with point lights on a batch, a second, additive pass of it.
    if gs.tint_enabled == 0 && (*(*l).faces).lightmap() >= 0 && (*l).flags & 0x80000 == 0 {
        draw::set_mode(gr_mode_lightmap_multitexture);
        let mut cur: i32 = -1;
        let mut start: i32 = 0;
        let mut count: i32 = 0;
        for g in 0..(*mesh).num_groups.max(0) as usize {
            let grp = &*(*mesh).groups.add(g);
            let tex = (*(*l).faces.offset(face_base)).texture as isize;
            tcache::tcache_set(*tex_bms.offset(tex - 1), &mut u_scale, &mut v_scale, 0);
            let mut dup = (*mesh).vertex_dup.offset(vbase);
            let mut i = vbase;
            while i < vbase + grp.num_vertices as isize {
                let dd = *dup as isize;
                if dd >= 0 {
                    let j = i - dd;
                    *codes.offset(i) = *codes.offset(j);
                    *view.offset(i) = *view.offset(j);
                    if lit {
                        *colors.offset(i) = *colors.offset(j);
                        *point.offset(i) = *point.offset(j);
                    }
                    if *codes.offset(i) == 0 {
                        *proj.offset(i) = *proj.offset(j);
                    }
                } else {
                    if lit {
                        *point.offset(i) = levelrender_sum_point_lights(
                            colors.offset(i),
                            verts.offset(i),
                            (*mesh).normals.offset(i),
                            num_lights as i32,
                            lights,
                        ) as u8;
                    }
                    let p = vw.to_view(*verts.offset(i));
                    *proj.offset(i) = p;
                    *view.offset(i) = p;
                    let c = vw.code(p);
                    *codes.offset(i) = c;
                    if c == 0 {
                        let pp = &mut *proj.offset(i);
                        let k = (1.0 / w(pp.z)) as f32;
                        vw.project(pp, k);
                        if far_fade_on {
                            pp.z = far_fade(pp.z);
                        } else {
                            pp.z = k;
                        }
                    }
                }
                i += 1;
                dup = dup.add(1);
            }
            let mut lit_sum: i32 = 0;
            let mut at = count as isize; // cp, vp, t0, t1 of the C++: one index for all four
            let mut f = face_base;
            while f < face_base + grp.num_faces as isize {
                let lf = (*l).faces.offset(f);
                let bx = (*l).lightmap_boxes.offset(f) as *mut f32;
                let face = (*mesh).faces.offset(f);
                f += 1;
                if (*face).flags & 0x200 == 0 && !gr_check_normal_facing(&(*face).normal, verts.add((*face).v[0] as usize)) {
                    continue;
                }
                let c0 = *codes.add((*face).v[0] as usize);
                let c1 = *codes.add((*face).v[1] as usize);
                let c2 = *codes.add((*face).v[2] as usize);
                if c0 & c1 & c2 != 0 {
                    continue;
                }
                let mut face_count = 3;
                let clipped;
                if c0 | c1 | c2 != 0 {
                    n = 3;
                    clip = levelrender_face_vertex_colors(
                        l, face, lf as usize as i32, bx, codes, view, &mut n, colors, num_lights as i32,
                    );
                    if !(3..=8).contains(&n) {
                        continue;
                    }
                    clipped = true;
                    face_count = 3 * (n - 2);
                } else {
                    clipped = false;
                }
                let bm = *face_bms.offset((*lf).lightmap() as isize);
                if (bm != cur && count > start) || count + face_count > LEVELRENDER_GL_BATCH_LIMIT {
                    draw_batch(start, count - start, lit && lit_sum != 0, pixel);
                    if lit && lit_sum != 0 {
                        cur = -1;
                    }
                    // The batch restarts only when three more vertices would pass the limit (D5804).
                    if count + 3 > LEVELRENDER_GL_BATCH_LIMIT {
                        count = 0;
                    }
                    at = count as isize;
                    start = count;
                    lit_sum = 0;
                }
                if pixel {
                    // By the face, not by its corners: a light over the middle of a large one counts too.
                    let v = |k: usize| unsafe { *verts.add((*face).v[k] as usize) };
                    lit_sum += pixel_light::reaches(v(0), v(1), v(2)) as i32;
                } else if lit {
                    lit_sum += *point.add((*face).v[0] as usize) as i32
                        + *point.add((*face).v[1] as usize) as i32
                        + *point.add((*face).v[2] as usize) as i32;
                }
                if bm != cur {
                    tcache::tcache_set(bm, &mut u_scale, &mut v_scale, 1);
                    cur = bm;
                }
                if clipped {
                    let fan = *fans.offset(n as isize);
                    for k in 0..face_count as isize {
                        let gv = *clip.offset(*fan.offset(k) as isize);
                        let s = (*gv).sw;
                        let vp = &mut *pos.offset(at);
                        vp.x = (*gv).sx;
                        vp.y = (*gv).sy;
                        if far_fade_on {
                            (*gv).sw = far_fade((*gv).p.z);
                        }
                        vp.z = depth((*gv).sw);
                        let cp = &mut *rgba.offset(at);
                        cp[3] = vw.fog_alpha((*gv).p.z);
                        if pixel {
                            *places.offset(at) = clipped_place(mesh, verts, view, face, gv);
                            *grey.offset(at) = false;
                        }
                        if lit {
                            cp[0] = (*gv).rgba[0];
                            cp[1] = (*gv).rgba[1];
                            cp[2] = (*gv).rgba[2];
                        }
                        *tc0.offset(at) = [s * (*gv).u, s * (*gv).v, 0.0, s];
                        *tc1.offset(at) = [s * (*gv).u2, s * (*gv).v2, 0.0, s];
                        at += 1;
                    }
                } else {
                    for k in 0..3usize {
                        let v = (*face).v[k] as usize;
                        let pv = *proj.add(v);
                        let s = pv.z;
                        let vp = &mut *pos.offset(at);
                        vp.x = pv.x;
                        vp.y = pv.y;
                        vp.z = if far_fade_on { depth(far_fade((*view.add(v)).z)) } else { depth(pv.z) };
                        let cp = &mut *rgba.offset(at);
                        cp[3] = vw.fog_alpha((*view.add(v)).z);
                        if pixel {
                            let j = first_of(mesh, v);
                            *places.offset(at) = [*verts.add(j), *(*mesh).normals.add(j)];
                            *grey.offset(at) = true; // as the next lines
                        }
                        if lit {
                            // The original's: all three bytes from the red component (D5804).
                            let r = cvtt(w((*colors.add(v)).x) * 255.0) as u8;
                            cp[0] = r;
                            cp[1] = r;
                            cp[2] = r;
                        }
                        let uv = *(*mesh).uvs.add(v);
                        *tc0.offset(at) = [s * uv.x, s * uv.y, 0.0, s];
                        *tc1.offset(at) = [s * *bx.add(k), s * *bx.add(k + 3), 0.0, s];
                        at += 1;
                    }
                }
                count += face_count;
            }
            if count > start {
                draw_batch(start, count - start, lit && lit_sum != 0, pixel);
                if lit && lit_sum != 0 {
                    cur = -1;
                }
                start = count;
            }
            face_base += grp.num_faces as isize;
            vbase += grp.num_vertices as isize;
        }
        return;
    }

    // Plain: the group's vertices at their vertex index, clipped polygons appended after the mesh's vertices (for the
    // whole object), one indexed draw per group.
    let mut cur: i32 = -1;
    let mut count: i32 = (*mesh).num_vertices;
    let tint = gs.tint_enabled != 0;
    for g in 0..(*mesh).num_groups.max(0) as usize {
        let grp = &*(*mesh).groups.add(g);
        let tex = (*(*l).faces.offset(face_base)).texture;
        let flat = (tex == 0) as i32;
        if flat != cur {
            draw::set_mode(if tex != 0 { gr_mode_mesh_alpha } else { gr_mode_flat_alpha });
            cur = flat;
        }
        if tex != 0 {
            tcache::tcache_set(*tex_bms.offset(tex as isize - 1), &mut u_scale, &mut v_scale, 0);
        }
        let mut i = vbase;
        while i < vbase + grp.num_vertices as isize {
            let dd = *(*mesh).vertex_dup.offset(i) as isize;
            let vp = pos.offset(i);
            if pixel {
                let j = first_of(mesh, i as usize);
                *places.offset(i) = [*verts.add(j), *(*mesh).normals.add(j)];
            }
            if dd >= 0 {
                *view.offset(i) = *view.offset(i - dd);
                *codes.offset(i) = *codes.offset(i - dd);
                if lit {
                    *colors.offset(i) = *colors.offset(i - dd);
                }
                if *codes.offset(i) != 0 {
                    i += 1;
                    continue;
                }
                *vp = *vp.offset(-dd);
            } else {
                // The light count is not kept on this path (the vertex colours are).
                if lit && !pixel {
                    levelrender_sum_point_lights(colors.offset(i), verts.offset(i), (*mesh).normals.offset(i), num_lights as i32, lights);
                }
                *vp = vw.to_view(*verts.offset(i));
                *view.offset(i) = *vp;
                let c = vw.code(*vp);
                *codes.offset(i) = c;
                if c != 0 {
                    i += 1;
                    continue;
                }
                let k = (1.0 / w((*vp).z)) as f32;
                if far_fade_on {
                    (*vp).z -= gr_scale_by_far_clip(0.1);
                }
                (*vp).z = depth((1.0 / w((*vp).z)) as f32);
                vw.project(&mut *vp, k);
            }
            let z = (*view.offset(i)).z;
            let k = (1.0 / w(z)) as f32;
            let uv = *(*mesh).uvs.offset(i);
            *tc0.offset(i) = [k * uv.x, k * uv.y, 0.0, k];
            let cp = &mut *rgba.offset(i);
            cp[3] = vw.fog_alpha(z);
            let rgb = rgb_at((*l).vertex_rgb, i as usize);
            if tint {
                let mut s = (rgb[0] as i32 + rgb[1] as i32 + rgb[2] as i32) as f32;
                if s < 0.0 {
                    s = 0.0;
                } else if s > 255.0 {
                    s = 255.0;
                }
                cp[0] = cvtt(w(s) * w(gs.tint_r)) as u8;
                cp[1] = cvtt(w(s) * w(gs.tint_g)) as u8;
                cp[2] = cvtt(w(s) * w(gs.tint_b)) as u8;
            } else if lit && !pixel {
                let cl = *colors.offset(i);
                let br = |b: u8, x: f32| {
                    let col = (b as i32).wrapping_sub(cvtt(w(x) * -255.0));
                    (if col > 255 { 255 } else { col }) as u8
                };
                cp[0] = br(rgb[0], cl.x);
                cp[1] = br(rgb[1], cl.y);
                cp[2] = br(rgb[2], cl.z);
            } else {
                cp[0] = rgb[0];
                cp[1] = rgb[1];
                cp[2] = rgb[2];
            }
            i += 1;
        }
        let mut ip = addr_of_mut!(levelrender_gl_indices) as *mut u16;
        let mut num_idx: i32 = 0;
        let mut f = face_base;
        while f < face_base + grp.num_faces as isize {
            let face = (*mesh).faces.offset(f);
            let lf = (*l).faces.offset(f);
            f += 1;
            if (*face).flags & 0x200 == 0 && !gr_check_normal_facing(&(*face).normal, verts.add((*face).v[0] as usize)) {
                continue;
            }
            let c0 = *codes.add((*face).v[0] as usize);
            let c1 = *codes.add((*face).v[1] as usize);
            let c2 = *codes.add((*face).v[2] as usize);
            if c0 & c1 & c2 != 0 {
                continue;
            }
            let mut face_count = 3;
            if c0 | c1 | c2 != 0 {
                n = 3;
                clip = levelrender_face_vertex_colors(
                    l, face, lf as usize as i32, null_mut(), codes, view, &mut n, colors, if pixel { 0 } else { num_lights as i32 },
                );
                if n < 3 {
                    continue;
                }
                face_count = 3 * (n - 2);
                let fan = *fans.offset(n as isize);
                for k in 0..face_count as isize {
                    let gv = *clip.offset(*fan.offset(k) as isize);
                    if (*gv).flags & 4 != 0 {
                        *ip.offset(k) = count as u16;
                        let at = count as isize;
                        count += 1;
                        let vp = &mut *pos.offset(at);
                        vp.x = (*gv).sx;
                        vp.y = (*gv).sy;
                        vp.z = if far_fade_on { depth(far_fade((*gv).p.z)) } else { depth((*gv).sw) };
                        let cp = &mut *rgba.offset(at);
                        cp[3] = vw.fog_alpha((*gv).p.z);
                        cp[0] = (*gv).rgba[0];
                        cp[1] = (*gv).rgba[1];
                        cp[2] = (*gv).rgba[2];
                        if pixel {
                            *places.offset(at) = clipped_place(mesh, verts, view, face, gv);
                        }
                        *tc0.offset(at) = [(*gv).u * (*gv).sw, (*gv).v * (*gv).sw, 0.0, (*gv).sw];
                    } else {
                        *ip.offset(k) = (*face).v[(*gv).index as usize];
                    }
                }
            } else {
                core::ptr::copy_nonoverlapping((*face).v.as_ptr(), ip, 3);
            }
            ip = ip.offset(face_count as isize);
            num_idx += face_count;
        }
        vbase += grp.num_vertices as isize;
        face_base += grp.num_faces as isize;
        draw_elements(addr_of!(levelrender_gl_indices) as *const u16, num_idx, pixel);
    }
}
