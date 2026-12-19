// engine/rust/levelrender_record.h - the Rust port, round 11 (2026-12-19): check mode's recorder macros for
// game/levelrender.cpp. Not original source. Included (without a guard, twice) inside the windows of level_lights_setup and
// levelrender_draw_list_opengl, with RUST_LEVELRENDER_CHECK only: the C++ bodies' world calls then go through the
// functions of modern/rust_levelrender.cpp (declared in levelrender_rust.h). From the second inclusion on, the names stay
// redefined to the end of the unit; the draw list is its last function.
#undef light_reset_all
#undef light_set_ambient
#undef light_create_spot
#undef light_create_point
#undef glVertexPointer
#undef glColorPointer
#undef glTexCoordPointer
#undef gl_active_texture_arb
#undef gl_client_active_texture_arb
#undef gr_opengl_set_mode
#undef gr_opengl_tcache_set
#undef glDrawArrays
#undef glDrawElements
#define light_reset_all lr_light_reset_all
#define light_set_ambient lr_light_set_ambient
#define light_create_spot lr_light_create_spot
#define light_create_point lr_light_create_point
#define glVertexPointer lr_glVertexPointer
#define glColorPointer lr_glColorPointer
#define glTexCoordPointer lr_glTexCoordPointer
#define gl_active_texture_arb lr_active_texture
#define gl_client_active_texture_arb lr_client_active_texture
#define gr_opengl_set_mode lr_set_mode
#define gr_opengl_tcache_set lr_tcache_set
#define glDrawArrays lr_glDrawArrays
#define glDrawElements lr_glDrawElements
