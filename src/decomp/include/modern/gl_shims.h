// modern/gl_shims.h - the OpenGL shims of the drawing units (round 10, helper, 2026-12-18; src/rust/notes/gl_trace.md).
// Not original source. The 64-bit builds only (GL_SHIMS: MODERN_BUILD and _WIN64); the VC6 byte-match build and the
// 32-bit clang build see nothing of this header.
//
// Every OpenGL call of vsdk/gr_opengl.cpp, game/levelrender.cpp and vsdk/unnamed_ca_mesh_0x50af80.cpp goes through one
// small C function, gl_shim_<name>, with the API's exact arguments; the Rust port of those units calls the same ones
// (the owner's answer of 2026-12-18; they move into Rust at the host round, docs/future/rust-full-port.md, "Before the
// switch"). A unit defines GL_SHIM_UNIT and includes this header after its other includes: its gl* calls are then
// macros for the shims. They are function-like, so the two multitexture pointers keep their names where they are
// defined and assigned (gl_init_multitexture).
// glViewport and glReadPixels: the shims log the game's arguments and call modern_gl_viewport / modern_gl_read_pixels
// (modern/display.cpp), as gr_opengl.cpp's own renames did.
// Not covered: the wgl* calls and SwapBuffers (the host's), gluLookAt / gluPerspective (a function without a caller),
// and what modern/ draws itself (gamma, captures, the bars, movies).
// [Debug] GlTrace=1 (64-bit FIXED_BUILD builds): a per-frame hash of these calls (modern/gl_shims.cpp,
// tools/gl-trace-diff.mjs). Off, a shim costs one test of a flag.
#ifndef MODERN_GL_SHIMS_H
#define MODERN_GL_SHIMS_H

#if defined(MODERN_BUILD) && defined(_WIN64)
#define GL_SHIMS 1
#endif

#ifdef GL_SHIMS

#include "vsdk/gr/opengl/gl_min.h"

// X(name, (parameters), (arguments)): the calls that return nothing.
#define GL_SHIM_VOID_ENTRIES(X) \
    X(glAlphaFunc, (GLenum func, GLclampf ref), (func, ref)) \
    X(glArrayElement, (GLint i), (i)) \
    X(glBegin, (GLenum mode), (mode)) \
    X(glBindTexture, (GLenum target, GLuint texture), (target, texture)) \
    X(glBlendFunc, (GLenum sfactor, GLenum dfactor), (sfactor, dfactor)) \
    X(glClear, (GLbitfield mask), (mask)) \
    X(glClearDepth, (GLclampd depth), (depth)) \
    X(glColor4ub, (GLubyte r, GLubyte g, GLubyte b, GLubyte a), (r, g, b, a)) \
    X(glColor4ubv, (const GLubyte *v), (v)) \
    X(glColorPointer, (GLint size, GLenum type, GLsizei stride, const GLvoid *p), (size, type, stride, p)) \
    X(glCullFace, (GLenum mode), (mode)) \
    X(glDeleteTextures, (GLsizei n, const GLuint *textures), (n, textures)) \
    X(glDepthFunc, (GLenum func), (func)) \
    X(glDepthMask, (GLboolean flag), (flag)) \
    X(glDepthRange, (GLclampd z_near, GLclampd z_far), (z_near, z_far)) \
    X(glDisable, (GLenum cap), (cap)) \
    X(glDisableClientState, (GLenum array), (array)) \
    X(glDrawArrays, (GLenum mode, GLint first, GLsizei count), (mode, first, count)) \
    X(glDrawElements, (GLenum mode, GLsizei count, GLenum type, const GLvoid *indices), (mode, count, type, indices)) \
    X(glEnable, (GLenum cap), (cap)) \
    X(glEnableClientState, (GLenum array), (array)) \
    X(glEnd, (void), ()) \
    X(glFinish, (void), ()) \
    X(glFogf, (GLenum pname, GLfloat param), (pname, param)) \
    X(glFogfv, (GLenum pname, const GLfloat *params), (pname, params)) \
    X(glFogi, (GLenum pname, GLint param), (pname, param)) \
    X(glGetIntegerv, (GLenum pname, GLint *params), (pname, params)) \
    X(glHint, (GLenum target, GLenum mode), (target, mode)) \
    X(glLoadIdentity, (void), ()) \
    X(glMatrixMode, (GLenum mode), (mode)) \
    X(glOrtho, (GLdouble l, GLdouble r, GLdouble b, GLdouble t, GLdouble n, GLdouble f), (l, r, b, t, n, f)) \
    X(glPixelStorei, (GLenum pname, GLint param), (pname, param)) \
    X(glPushMatrix, (void), ()) \
    X(glReadBuffer, (GLenum mode), (mode)) \
    X(glReadPixels, (GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, GLenum type, GLvoid *pixels), \
      (x, y, w, h, format, type, pixels)) \
    X(glRecti, (GLint x1, GLint y1, GLint x2, GLint y2), (x1, y1, x2, y2)) \
    X(glTexCoordPointer, (GLint size, GLenum type, GLsizei stride, const GLvoid *p), (size, type, stride, p)) \
    X(glTexEnvi, (GLenum target, GLenum pname, GLint param), (target, pname, param)) \
    X(glTexImage2D, (GLenum target, GLint level, GLint internal, GLsizei w, GLsizei h, GLint border, GLenum format, \
      GLenum type, const GLvoid *pixels), (target, level, internal, w, h, border, format, type, pixels)) \
    X(glTexParameteri, (GLenum target, GLenum pname, GLint param), (target, pname, param)) \
    X(glTexSubImage2D, (GLenum target, GLint level, GLint x, GLint y, GLsizei w, GLsizei h, GLenum format, \
      GLenum type, const GLvoid *pixels), (target, level, x, y, w, h, format, type, pixels)) \
    X(glVertex2i, (GLint x, GLint y), (x, y)) \
    X(glVertex3f, (GLfloat x, GLfloat y, GLfloat z), (x, y, z)) \
    X(glVertexPointer, (GLint size, GLenum type, GLsizei stride, const GLvoid *p), (size, type, stride, p)) \
    X(glViewport, (GLint x, GLint y, GLsizei w, GLsizei h), (x, y, w, h)) \
    X(gl_active_texture_arb, (GLenum unit), (unit)) \
    X(gl_client_active_texture_arb, (GLenum unit), (unit))

#ifdef __cplusplus
extern "C" {
#endif
#define GL_SHIM_DECLARE(name, params, args) void gl_shim_##name params;
GL_SHIM_VOID_ENTRIES(GL_SHIM_DECLARE)
#undef GL_SHIM_DECLARE
const GLubyte *gl_shim_glGetString(GLenum name);
void gl_trace_frame(void);      // once per game frame (modern/gr_trace.cpp, which exp_frame_end calls)

// ---- check mode: record and replay (round 11, 2026-12-19; src/rust/notes/gl_trace.md, "The recorder") ----
// The C++ side first, its calls made and recorded; then the Rust side, whose calls are not made: each is matched to the
// next record by name, arguments and the data it reads, and answered from it. Per thread. A nested begin only counts (its
// end uncounts): a compared function called while gl_shim_mode() is not 0 runs its C++ alone and does not compare.
#ifdef RUST_GL_TRACE_RETIRED
static __inline int gl_shim_mode(void) { return 0; }    // no recorder in the --retire exe (round 15)
#else
int  gl_shim_mode(void);                        // 0 off, 1 recording, 2 replaying
#endif
void gl_shim_rec_begin(void);
void gl_shim_rec_end(void);
void gl_shim_replay_begin(void);
int  gl_shim_replay_end(char *why, int cap);    // the number of differences, the first described; the record is dropped
void gl_shim_rec_abandon(void);
int  gl_shim_rec_count(void);                   // calls recorded since rec_begin
void gl_shim_suspend(void);                     // puts the record aside (8 deep): the calls are made and not recorded, and
void gl_shim_resume(void);                      // a comparison of its own may run inside
void gl_shim_track(void);                       // follow the arrays and the state from now on: by itself in the builds that
                                                // check a drawing module, else before the first OpenGL call
#ifdef __cplusplus
}
#endif

// Stand-in for the out-of-game test of the character mesh (tools/rust-ca_mesh-difftest.mjs), which links the glue
// modern/rust_ca_mesh.cpp but not gl_shims.cpp and records the OpenGL calls itself: the shims the mesh uses pass on.
#if defined(CA_MESH_DIFFTEST) && defined(GL_SHIM_UNIT)
extern gl_active_texture_proc gl_active_texture_arb, gl_client_active_texture_arb;
extern "C" {
void gl_shim_gl_active_texture_arb(GLenum unit) { gl_active_texture_arb(unit); }
void gl_shim_gl_client_active_texture_arb(GLenum unit) { gl_client_active_texture_arb(unit); }
void gl_shim_glTexCoordPointer(GLint n, GLenum type, GLsizei stride, const GLvoid *p) { glTexCoordPointer(n, type, stride, p); }
void gl_shim_glColorPointer(GLint n, GLenum type, GLsizei stride, const GLvoid *p) { glColorPointer(n, type, stride, p); }
void gl_shim_glVertexPointer(GLint n, GLenum type, GLsizei stride, const GLvoid *p) { glVertexPointer(n, type, stride, p); }
void gl_shim_glDrawElements(GLenum mode, GLsizei n, GLenum type, const GLvoid *i) { glDrawElements(mode, n, type, i); }
}
#endif

#ifdef GL_SHIM_UNIT
#undef glViewport               // gr_opengl.cpp's renames to modern_gl_*: the shims call those
#undef glReadPixels
#define glAlphaFunc(...) gl_shim_glAlphaFunc(__VA_ARGS__)
#define glArrayElement(...) gl_shim_glArrayElement(__VA_ARGS__)
#define glBegin(...) gl_shim_glBegin(__VA_ARGS__)
#define glBindTexture(...) gl_shim_glBindTexture(__VA_ARGS__)
#define glBlendFunc(...) gl_shim_glBlendFunc(__VA_ARGS__)
#define glClear(...) gl_shim_glClear(__VA_ARGS__)
#define glClearDepth(...) gl_shim_glClearDepth(__VA_ARGS__)
#define glColor4ub(...) gl_shim_glColor4ub(__VA_ARGS__)
#define glColor4ubv(...) gl_shim_glColor4ubv(__VA_ARGS__)
#define glColorPointer(...) gl_shim_glColorPointer(__VA_ARGS__)
#define glCullFace(...) gl_shim_glCullFace(__VA_ARGS__)
#define glDeleteTextures(...) gl_shim_glDeleteTextures(__VA_ARGS__)
#define glDepthFunc(...) gl_shim_glDepthFunc(__VA_ARGS__)
#define glDepthMask(...) gl_shim_glDepthMask(__VA_ARGS__)
#define glDepthRange(...) gl_shim_glDepthRange(__VA_ARGS__)
#define glDisable(...) gl_shim_glDisable(__VA_ARGS__)
#define glDisableClientState(...) gl_shim_glDisableClientState(__VA_ARGS__)
#define glDrawArrays(...) gl_shim_glDrawArrays(__VA_ARGS__)
#define glDrawElements(...) gl_shim_glDrawElements(__VA_ARGS__)
#define glEnable(...) gl_shim_glEnable(__VA_ARGS__)
#define glEnableClientState(...) gl_shim_glEnableClientState(__VA_ARGS__)
#define glEnd() gl_shim_glEnd()
#define glFinish() gl_shim_glFinish()
#define glFogf(...) gl_shim_glFogf(__VA_ARGS__)
#define glFogfv(...) gl_shim_glFogfv(__VA_ARGS__)
#define glFogi(...) gl_shim_glFogi(__VA_ARGS__)
#define glGetIntegerv(...) gl_shim_glGetIntegerv(__VA_ARGS__)
#define glGetString(...) gl_shim_glGetString(__VA_ARGS__)
#define glHint(...) gl_shim_glHint(__VA_ARGS__)
#define glLoadIdentity() gl_shim_glLoadIdentity()
#define glMatrixMode(...) gl_shim_glMatrixMode(__VA_ARGS__)
#define glOrtho(...) gl_shim_glOrtho(__VA_ARGS__)
#define glPixelStorei(...) gl_shim_glPixelStorei(__VA_ARGS__)
#define glPushMatrix() gl_shim_glPushMatrix()
#define glReadBuffer(...) gl_shim_glReadBuffer(__VA_ARGS__)
#define glReadPixels(...) gl_shim_glReadPixels(__VA_ARGS__)
#define glRecti(...) gl_shim_glRecti(__VA_ARGS__)
#define glTexCoordPointer(...) gl_shim_glTexCoordPointer(__VA_ARGS__)
#define glTexEnvi(...) gl_shim_glTexEnvi(__VA_ARGS__)
#define glTexImage2D(...) gl_shim_glTexImage2D(__VA_ARGS__)
#define glTexParameteri(...) gl_shim_glTexParameteri(__VA_ARGS__)
#define glTexSubImage2D(...) gl_shim_glTexSubImage2D(__VA_ARGS__)
#define glVertex2i(...) gl_shim_glVertex2i(__VA_ARGS__)
#define glVertex3f(...) gl_shim_glVertex3f(__VA_ARGS__)
#define glVertexPointer(...) gl_shim_glVertexPointer(__VA_ARGS__)
#define glViewport(...) gl_shim_glViewport(__VA_ARGS__)
#define gl_active_texture_arb(...) gl_shim_gl_active_texture_arb(__VA_ARGS__)
#define gl_client_active_texture_arb(...) gl_shim_gl_client_active_texture_arb(__VA_ARGS__)
#endif // GL_SHIM_UNIT

#endif // GL_SHIMS
#endif // MODERN_GL_SHIMS_H
