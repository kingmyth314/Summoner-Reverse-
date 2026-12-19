// Link stand-ins of the levelrender difftest (tools/rust-levelrender-difftest.mjs): the names that game/levelrender.cpp and
// the vsdk units beside it refer to and the test does not call (the Glide and Direct3D draw lists), or that do not matter to it.
#include <stdio.h>
#include <stdlib.h>
#include <windows.h>
#include "vsdk/gr/gr.h"
#include "vsdk/gr/directx/gr_direct3d.h"
#include "vsdk/gr/glide/gr_glide.h"
#include "vsdk/gr/unnamed_gr_poly_0x5450c0.h"
#include "vsdk/geom/vfx.h"
#include "vsdk/vfile/file.h"
#include "vsdk/os/debug.h"
#include "engine/rendering/levelrender.h"

static void never(const char *what) { printf("the test reached %s\n", what); exit(4); }
vector3 operator*(float s, const vector3 &v) { return vector3(v.x * s, v.y * s, v.z * s); }
void attached_light::reset() {}
void gr_poly_reset_clip_verts() {}
vector3 file_zero_vector;
quaternion file_identity_quaternion;
char File::read_int8(int, char d) { return d; }
bool File::read_bool(int, bool d) { return d; }
int File::read_int(int, int d) { return d; }
float File::read_float(int, float d) { return d; }
void File::read_string(char *, int, int, const char *) {}
void File::read_vector(vector3 *, int, const vector3 *) {}
void File::read_quaternion(quaternion *, int, const quaternion *) {}
void File::write_int(int) {}
lobj::lobj() {}
bool gr_poly_clip_verts_ready;

void DebugError(const char *, int, const char *) { never("DebugError"); }
bool d3d_use_vertex_buffer;
void *d3d_direct3d;
DWORD gr_d3d_lock_discard, gr_d3d_lock_nooverwrite;
const char *ddraw_error_string(HRESULT) { return ""; }
HRESULT gr_d3d_set_default_transforms(IDirect3DDevice7 *, float) { never("gr_d3d_set_default_transforms"); return 0; }
void gr_d3d_set_state(gr::Mode) { never("gr_d3d_set_state"); }
int gr_d3d_tcache_set(int, int, int, float *, float *, bool) { never("gr_d3d_tcache_set"); return 0; }
bool glide_close_on_deactivate;
volatile int glide_pending_deactivations;
grDrawPlanarPolygon_t glide_grDrawPlanarPolygon;
grDrawPlanarPolygonVertexList_t glide_grDrawPlanarPolygonVertexList;
void gr_glide_set_mode(gr::Mode) { never("gr_glide_set_mode"); }
int gr_glide_tcache_set(int, int, int, float *, float *, bool) { never("gr_glide_tcache_set"); return 0; }
