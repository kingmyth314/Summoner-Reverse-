// vk_device_cnames.h - round 14 stage 2 (vk_a, 2026-12-22; src/rust/notes/vk_host.md, notes/host-cnames.md). Not original source.
// Included first by modern/vk_device.cpp and modern/vk_post.cpp under RUST_HOST_VK_DEVICE: their public functions are
// renamed cpp_* (the C++ host, the reference, kept whole), so the public names are the Rust's
// (src/rust/pathfinding/src/host_vk_device/), which picks [Debug] RustHost. The names are renamed before the headers, so
// the headers declare the cpp_* forms and the calls inside these two files stay in the C++ host. vk_internal.h's names
// have C linkage; vk.h's six (vk_init ... vk_window_active) keep C++ linkage and get their public definitions in the glue
// file modern/rust_host_vk_device.cpp.
#ifndef MODERN_VK_DEVICE_CNAMES_H
#define MODERN_VK_DEVICE_CNAMES_H
#ifdef RUST_HOST_VK_DEVICE
// vk_internal.h, vk_device.cpp's
#define vk_now_ms cpp_vk_now_ms
#define vk_present_intervals cpp_vk_present_intervals
#define vk_memory_type cpp_vk_memory_type
#define vk_create_buffer cpp_vk_create_buffer
#define vk_destroy_buffer cpp_vk_destroy_buffer
#define vk_image_barrier cpp_vk_image_barrier
#define vk_resume_rendering cpp_vk_resume_rendering
#define vk_suspend_rendering cpp_vk_suspend_rendering
#define vk_target_image cpp_vk_target_image
#define vk_target_view cpp_vk_target_view
#define vk_begin_frame cpp_vk_begin_frame
#define vk_end_frame cpp_vk_end_frame
#define vk_cmd cpp_vk_cmd
#define vk_wait_idle cpp_vk_wait_idle
#define vk_begin_transfer cpp_vk_begin_transfer
#define vk_end_transfer cpp_vk_end_transfer
#define vk_read_window cpp_vk_read_window
#define vk_read_swapchain cpp_vk_read_swapchain
#define vk_game_to_window cpp_vk_game_to_window
// vk_internal.h, vk_post.cpp's
#define vk_post_init cpp_vk_post_init
#define vk_post_close cpp_vk_post_close
#define vk_post_frame cpp_vk_post_frame
#define vk_post_resize cpp_vk_post_resize
#define vk_post_set_samples cpp_vk_post_set_samples
// vk.h (C++ linkage; the pasted vk_##name of DECLARE_VK is rescanned, so close and flip are renamed there too)
#define vk_init cpp_vk_init
#define vk_init_context cpp_vk_init_context
#define vk_gr_init cpp_vk_gr_init
#define vk_window_active cpp_vk_window_active
#define vk_gr_opengl_close cpp_vk_gr_opengl_close
#define vk_gr_opengl_flip cpp_vk_gr_opengl_flip
// Their cpp_* forms get C linkage here, before vk.h's (later) declarations, which then keep it whichever linkage vk.h
// has ([dcl.link]: a declaration without a linkage specification after one with it keeps the earlier one). HWND is
// struct HWND__ * (windows.h, STRICT), so windows.h is not needed yet.
struct HWND__;
extern "C" {
bool cpp_vk_init(struct HWND__ *hwnd);
void cpp_vk_init_context(struct HWND__ *hwnd);
void cpp_vk_gr_init(struct HWND__ *hwnd);
void cpp_vk_window_active(bool active);
void cpp_vk_gr_opengl_close();
void cpp_vk_gr_opengl_flip();
}
#endif
#endif
