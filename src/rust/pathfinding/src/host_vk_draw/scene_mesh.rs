//! modern/vk_scene_mesh.cpp in Rust: the character meshes in Vulkan. Follows the C++ (which follows
//! gr_opengl_render_character_mesh, Sum.exe 0x50cd00) statement by statement, in the same work buffers (the mesh unit's
//! globals), with the C++'s float semantics (D27228: the sums in the binary's order, the y of the skinning and 1 / z kept
//! in double where the C++ keeps them); the out-of-line C++ helpers (vector3::unrotate, normalize, the lights, the instance)
//! are called by their C++ names.
use super::draw::{self, PRIM_TRIANGLES};
use super::ffi::*;
use super::pixel_light::{self, Kind};
use super::pure;
use crate::glue::cvtt;
use super::shared::{vk_log, VkVertex};
use core::ptr::{addr_of, addr_of_mut};

#[inline(always)]
fn w(x: f32) -> f64 {
    x as f64
}

/// Room for two triangles per vertex (OpenGL's ca_mesh_indices has CA_MAX_MESH_VERTS entries; vk_scene_mesh.cpp).
const MAX_INDICES: usize = CA_MAX_MESH_VERTS * 6;
static mut INDICES: [u16; MAX_INDICES] = [0; MAX_INDICES];
static mut VERTS: [VkVertex; CA_MAX_MESH_VERTS] =
    [VkVertex { x: 0.0, y: 0.0, z: 0.0, color: 0, uv0: [0.0; 4], uv1: [0.0; 4] }; CA_MAX_MESH_VERTS];
static mut WARNED: bool = false;
/// [Display] PixelLight: the normals the shading takes (a doubled vertex has its first one's), and the vertices as drawn then.
static mut NORMALS: [V3; CA_MAX_MESH_VERTS] = [V3 { x: 0.0, y: 0.0, z: 0.0 }; CA_MAX_MESH_VERTS];
static mut PIXEL_VERTS: [pixel_light::Vertex; CA_MAX_MESH_VERTS] = [pixel_light::Vertex::NONE; CA_MAX_MESH_VERTS];

#[inline(always)]
unsafe fn rd<T: Copy>(base: *const u8, off: usize) -> T {
    (base.add(off) as *const T).read_unaligned()
}

/// glDrawElements(GL_TRIANGLES, n, GL_UNSIGNED_SHORT, indices) with the client arrays as the function sets them.
unsafe fn mesh_draw(num_indices: i32, max_index: i32) {
    if num_indices <= 0 || max_index >= CA_MAX_MESH_VERTS as i32 {
        return;
    }
    let verts = addr_of_mut!(VERTS) as *mut VkVertex;
    for j in 0..=max_index as usize {
        let p = (*addr_of!(ca_skin_positions))[j];
        *verts.add(j) = VkVertex {
            x: p.x,
            y: p.y,
            z: p.z, // gr_vertex_depth's value
            color: pure::pack_color((*addr_of!(ca_gl_mesh_colors))[j]),
            uv0: (*addr_of!(ca_gl_mesh_texcoords))[j],
            uv1: [0.0; 4], // stage 1 is off in gr_mode_mesh_alpha
        };
    }
    draw::draw(PRIM_TRIANGLES, verts, max_index + 1, addr_of!(INDICES) as *const u16, num_indices);
}

/// `mesh_draw` with the light per pixel, or (`Kind::Plain`) without a light but by the same shaders: the second pass over a mesh must meet
/// the depth of the first.
unsafe fn mesh_draw_pixel(num_indices: i32, max_index: i32, kind: Kind) {
    if num_indices <= 0 || max_index >= CA_MAX_MESH_VERTS as i32 {
        return;
    }
    let verts = addr_of_mut!(PIXEL_VERTS) as *mut pixel_light::Vertex;
    for j in 0..=max_index as usize {
        let p = (*addr_of!(ca_skin_positions))[j];
        let t = (*addr_of!(ca_gl_mesh_texcoords))[j];
        *verts.add(j) = pixel_light::Vertex {
            x: p.x,
            y: p.y,
            z: p.z,
            color: pure::pack_color((*addr_of!(ca_gl_mesh_colors))[j]),
            uv0: [t[0], t[1], t[3]],
            place: (*addr_of!(ca_model_verts))[j],
            normal: (*addr_of!(NORMALS))[j],
        };
    }
    pixel_light::triangles(verts, max_index + 1, addr_of!(INDICES) as *const u16, num_indices, kind);
}

/// The selected lights into the draw's block. False: this mesh is shaded per vertex (the setting is off, or nothing but the ambient light
/// shines on it, or a light that the shaders do not know).
unsafe fn pixel_lights() -> bool {
    if !pixel_light::on() {
        return false;
    }
    let b = pixel_light::start(Kind::Character, [0.0; 3]);
    let Some(ambient) = crate::lights::selected(|l| b.push(l)) else { return false };
    if b.lights() == 0 {
        return false;
    }
    b.ambient(ambient);
    b.world(crate::lights::instance_to_world());
    let gs = &*addr_of!(gr_screen);
    if gs.tint_enabled == 1 {
        b.tint([gs.tint_r, gs.tint_g, gs.tint_b]);
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub unsafe fn render(mesh: *mut Vim, pos: *mut V3, orient: *mut Mat, light: *mut u8, _a5: i32, has_instance: i32, _a7: i32, _a8: i32) {
    if mesh.is_null() {
        return;
    }
    // +0x20 holds an int mask in a pointer field (D1711): its low 32 bits.
    let hide_mask = (rd::<u64>(light, LD_MODEL_PREFIX) as u32 as i32).wrapping_shl(6);
    let mut center = (*mesh).center;
    vector3_unrotate(&mut center, orient);
    center.x += (*pos).x;
    center.y += (*pos).y;
    center.z += (*pos).z;
    gr_start_instance(pos, orient, 1);
    lights_select_nearest(-1, &center, (*mesh).radius);
    lights_transform_selection();
    let pixel = pixel_lights();
    let normals_out = addr_of_mut!(NORMALS) as *mut V3;

    let skin_pos = addr_of_mut!(ca_skin_positions) as *mut V3;
    let skin_nrm = addr_of_mut!(ca_skin_normals) as *mut V3;
    let model = addr_of_mut!(ca_model_verts) as *mut V3;
    let colors = addr_of_mut!(ca_gl_mesh_colors) as *mut [u8; 4];
    let texc = addr_of_mut!(ca_gl_mesh_texcoords) as *mut [f32; 4];
    let done = addr_of_mut!(ca_vertex_done) as *mut u8;
    let idx = addr_of_mut!(INDICES) as *mut u16;
    let vm = &*addr_of!(gr_view_matrix);
    let gs = addr_of!(gr_screen);

    for i in 0..(*mesh).num_submeshes as usize {
        let sm = ((*mesh).submeshes as usize + i * 0x30) as *mut Submesh;
        if (*sm).size1 == 0 || (*sm).unk18 < 0 {
            continue;
        }
        let app: *const i32 = rd(light, LD_APPEARANCE);
        let bm = if !app.is_null() { *app.offset((*sm).unk18 as isize) } else { (*mesh).textures.as_ptr().offset((*sm).unk18 as isize).read() };
        draw::set_bitmap(gr_mode_mesh_alpha, bm, 0);
        let mut verts = (*sm).block[0] as usize as *mut V3;
        let normals = (*sm).block[1] as usize as *mut V3;
        if has_instance != 0 {
            let ci = ca_render_instance;
            let aa: i32 = rd(ci, CI_ACTION_ANIM);
            let anim = if aa > -1 { aa } else { rd::<i32>(ci, CI_STATE_ANIM) };
            let ch = ca_render_character;
            if anim > -1 && anim < rd::<i32>(ch, CH_NUM_ANIMS) {
                let s = *(ch.add(CH_SKELETONS) as *const *const u8).offset(anim as isize);
                if rd::<i32>(s, SK_NUM_MORPHS) != 0 {
                    ca_render_morph_vertices(sm);
                    verts = addr_of_mut!(ca_morph_vertices) as *mut V3;
                }
            }
        }
        let uv = (*sm).block[2] as usize as *const f32;
        let dup = (*sm).block[4] as usize as *const i16;
        let n0 = (*sm).size0 as i32;
        for j in 0..n0 as isize {
            let wv: f32;
            let dj = *dup.offset(j);
            if dj >= 0 {
                let d = dj as isize;
                *done.offset(j) = *done.offset(j - d);
                if *done.offset(j) == 0 {
                    continue;
                }
                *model.offset(j) = *model.offset(j - d);
                if pixel {
                    *normals_out.offset(j) = *normals_out.offset(j - d);
                }
                *skin_pos.offset(j) = *skin_pos.offset(j - d);
                (*colors.offset(j))[3] = rd::<i32>(light, LD_UNK08) as u8;
                let src = *colors.offset(j - d);
                (*colors.offset(j))[0] = src[0];
                (*colors.offset(j))[1] = src[1];
                (*colors.offset(j))[2] = src[2];
                wv = (*texc.offset(j - d))[3];
            } else {
                let p = &mut *skin_pos.offset(j);
                let nn = &mut *skin_nrm.offset(j);
                let ci = ca_render_instance;
                if !ci.is_null() {
                    let skin: *const M43 = rd(ci, CI_SKIN);
                    nn.x = 0.0;
                    nn.y = 0.0;
                    p.x = 0.0;
                    p.y = 0.0;
                    p.z = 0.0;
                    nn.z = 0.0;
                    let bw = ((*sm).block[5] as usize as *const u8).offset(j * 8);
                    let vj = *verts.offset(j);
                    let nj = *normals.offset(j);
                    for k in 0..4 {
                        if *bw.add(k) == 0 {
                            continue;
                        }
                        let wt = *bw.add(k) as f32;
                        let m = &(*skin.add(*bw.add(k + 4) as usize)).m;
                        let e = |r: usize, c: usize| w(m[r][c]);
                        let (x, y, z) = (w(vj.x), w(vj.y), w(vj.z));
                        let (nx, ny, nz) = (w(nj.x), w(nj.y), w(nj.z));
                        // D27228: the sums in the binary's order and y unrounded into the weighted sum.
                        let pos_y = z * e(2, 1) + y * e(1, 1) + x * e(0, 1) + e(3, 1);
                        let bz = (z * e(2, 2) + y * e(1, 2) + x * e(0, 2) + e(3, 2)) as f32;
                        let bx = (z * e(2, 0) + y * e(1, 0) + x * e(0, 0) + e(3, 0)) as f32;
                        // The normal takes the bone's translation too, as in all three back ends.
                        let ny2 = (nx * e(0, 1) + nz * e(2, 1) + ny * e(1, 1) + e(3, 1)) as f32;
                        let nz2 = (nx * e(0, 2) + nz * e(2, 2) + ny * e(1, 2) + e(3, 2)) as f32;
                        let nx2 = (nz * e(2, 0) + ny * e(1, 0) + nx * e(0, 0) + e(3, 0)) as f32;
                        p.x = (w(p.x) + w(bx) * w(wt)) as f32;
                        p.y = (w(p.y) + pos_y * w(wt)) as f32;
                        p.z = (w(p.z) + w(bz) * w(wt)) as f32;
                        nn.x = (w(nn.x) + w(nx2) * w(wt)) as f32;
                        nn.y = (w(nn.y) + w(ny2) * w(wt)) as f32;
                        nn.z = (w(nn.z) + w(nz2) * w(wt)) as f32;
                    }
                    p.x *= 0.0625; // the weights sum to 16
                    p.y *= 0.0625;
                    p.z *= 0.0625;
                    nn.x *= 0.0625;
                    nn.y *= 0.0625;
                    nn.z *= 0.0625;
                } else {
                    *p = *verts.offset(j);
                    *nn = *normals.offset(j);
                }
                *model.offset(j) = *p;
                *done.offset(j) = 1;
                p.x -= gr_view_pos.x;
                p.y -= gr_view_pos.y;
                p.z -= gr_view_pos.z;
                let z = p.z;
                let vy = (w(vm.u.y) * w(p.y) + w(vm.u.z) * w(z) + w(vm.u.x) * w(p.x)) as f32;
                let vz = (w(vm.f.z) * w(z) + w(vm.f.x) * w(p.x) + w(vm.f.y) * w(p.y)) as f32;
                p.x = (w(vm.r.y) * w(p.y) + w(vm.r.z) * w(z) + w(vm.r.x) * w(p.x)) as f32;
                p.y = vy;
                // D27228: 1 / z unrounded for the screen x.
                let rz = 1.0 / w(vz);
                p.z = rz as f32;
                p.x = ((rz * w(p.x) + 1.0) * w(gr_projection_xmul) + (*gs).offset_x as f64) as f32;
                p.y = ((1.0 - w(p.y) * w(p.z)) * w(gr_projection_ymul) + (*gs).offset_y as f64) as f32;
                if p.z < 0.0 {
                    // behind the viewer: its triangles are not drawn
                    *done.offset(j) = 0;
                    continue;
                }
                if !ci.is_null() {
                    vector3_normalize(nn);
                }
                if pixel {
                    *normals_out.offset(j) = *nn;
                } else {
                    let c = colors.offset(j) as *mut u8;
                    lights_shade_vertices(c, c.add(1), c.add(2), model.offset(j), nn, true, false, CA_SHADE_UNUSED_255);
                }
                (*colors.offset(j))[3] = rd::<i32>(light, LD_UNK08) as u8;
                if (*gs).tint_enabled == 1 && !pixel {
                    let cc = *colors.offset(j);
                    let mut grey = ((cc[0] as i32 + cc[1] as i32 + cc[2] as i32) as f64 * 0.75) as f32;
                    if grey < 0.0 {
                        grey = 0.0;
                    } else if grey > 255.0 {
                        grey = 255.0;
                    }
                    (*colors.offset(j))[0] = cvtt(w((*gs).tint_r) * w(grey)) as u8;
                    (*colors.offset(j))[1] = cvtt(w((*gs).tint_g) * w(grey)) as u8;
                    (*colors.offset(j))[2] = cvtt(w((*gs).tint_b) * w(grey)) as u8;
                }
                let p = &mut *skin_pos.offset(j);
                wv = p.z;
                p.z = (1.0 / w(wv)) as f32;
                p.z = pure::vertex_depth(p.z, gr_depth_scale, Gr_3d_zmult, Gr_3d_zmax);
            }
            let tc = &mut *texc.offset(j);
            tc[2] = 0.0;
            tc[3] = wv;
            tc[0] = wv * *uv.offset(j * 2);
            tc[1] = wv * *uv.offset(j * 2 + 1);
        }

        let tris = (*sm).block[3] as usize as *const Tri;
        let mut num_tris: i32 = 0;
        let mut max_index: i32 = -1;
        for t in 0..(*sm).size1 as usize {
            let tri = &*tris.add(t);
            if hide_mask & tri.flags as i32 != 0 {
                continue;
            }
            let (v0, v1, v2) = (tri.v[0] as isize, tri.v[1] as isize, tri.v[2] as isize);
            if *done.offset(v0) == 0 || *done.offset(v1) == 0 || *done.offset(v2) == 0 {
                continue;
            }
            if tri.flags as i32 & CA_TRI_TWO_SIDED == 0 {
                let (m0, m1, m2) = (*model.offset(v0), *model.offset(v1), *model.offset(v2));
                let a = V3 { x: m1.x - m0.x, y: m1.y - m0.y, z: m1.z - m0.z };
                let b = V3 { x: m2.x - m1.x, y: m2.y - m1.y, z: m2.z - m1.z };
                let n = V3 {
                    x: (w(a.y) * w(b.z) - w(a.z) * w(b.y)) as f32,
                    y: (w(a.z) * w(b.x) - w(a.x) * w(b.z)) as f32,
                    z: (w(a.x) * w(b.y) - w(a.y) * w(b.x)) as f32,
                };
                if !gr_check_normal_facing(&n, model.offset(v0)) {
                    continue;
                }
            }
            if num_tris as usize * 3 + 3 > MAX_INDICES {
                if !WARNED {
                    WARNED = true;
                    let mut b = [0 as core::ffi::c_char; 256];
                    crate::glue::cfmt::snprintf_ms!(b.as_mut_ptr(), 255, cs!("vulkan: a character sub-mesh has more than %d visible triangles; the rest not drawn"), (MAX_INDICES / 3) as i32);
                    vk_log(cs!("%s"), b.as_ptr());
                }
                break;
            }
            let at = num_tris as usize * 3;
            *idx.add(at) = tri.v[0] as u16;
            *idx.add(at + 1) = tri.v[1] as u16;
            *idx.add(at + 2) = tri.v[2] as u16;
            for c in 0..3 {
                if tri.v[c] > max_index {
                    max_index = tri.v[c];
                }
            }
            num_tris += 1;
        }
        if pixel {
            mesh_draw_pixel(num_tris * 3, max_index, Kind::Character);
        } else {
            mesh_draw(num_tris * 3, max_index);
        }
        // [Display] Shadows=Real (round 21): the skinned points of a character's mesh, for its shadow.
        crate::real_shadows::mesh(model.cast(), dup, n0 as usize, tris, (*sm).size1 as usize, hide_mask, pos.cast(), orient.cast(), rd::<i32>(light, LD_UNK08), has_instance != 0);

        // The second (environment) pass: the same triangles with the effect's bitmap, the light's tint and alpha.
        if vfx_render_bitmap >= 0 {
            draw::set_bitmap(gr_mode_mesh_alpha, vfx_render_bitmap, 0);
            let n = (*sm).size0 as i32;
            if n > 0 {
                let (r, g, b) = (*light.add(LD_TINT), *light.add(LD_TINT + 1), *light.add(LD_TINT + 2));
                for j in 0..n as usize {
                    *colors.add(j) = [r, g, b, vfx_render_alpha];
                }
            }
            if pixel {
                mesh_draw_pixel(num_tris * 3, max_index, Kind::Plain);
            } else {
                mesh_draw(num_tris * 3, max_index);
            }
        }
    }
    lights_pop_selection();
    gr_stop_instance();
}
