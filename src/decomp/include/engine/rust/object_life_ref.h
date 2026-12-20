// engine/rust/object_life_ref.h - the Rust port, round 12, module object_life (src/rust/notes/object_life.md,
// 2026-12-20): the reference classes of the constructors and destructors the module ports. Not original source. Used
// only with RUST_OBJECT_LIFE (the unit windows and modern/rust_object_life.cpp).
//
// A window renames the class (`#define X X_ol_cpp`) around the definition of X's constructor or destructor, so the
// C++ body becomes the constructor or destructor of X_ol_cpp, a class derived from X with no data of its own (helper_a's
// device 1: its base call, the public X::X / X::~X in the glue, is skipped for that object by FO_REF_SKIP when
// FO_CPP_CONSTRUCT / FO_CPP_DESTRUCT runs the reference). Each unit declares the classes it windows with these macros
// right before its window, after the class's own header; the glue declares all of them the same way (identical
// definitions in every unit, so one class).
#ifndef ENGINE_RUST_OBJECT_LIFE_REF_H
#define ENGINE_RUST_OBJECT_LIFE_REF_H

#define OL_REF_C(X) struct X##_ol_cpp : X { X##_ol_cpp(); };
#define OL_REF_D(X) struct X##_ol_cpp : X { ~X##_ol_cpp(); };
#define OL_REF_CD(X) struct X##_ol_cpp : X { X##_ol_cpp(); ~X##_ol_cpp(); };
#define OL_REF_MATRIX struct matrix_ol_cpp : matrix { matrix_ol_cpp(const vector3 &r, const vector3 &u, const vector3 &f); \
    matrix_ol_cpp(const matrix_ol_cpp &m); matrix_ol_cpp(float p, float b, float h); };
#define OL_REF_MATRIX43 struct matrix43_ol_cpp : matrix43 { \
    matrix43_ol_cpp(const vector3 &r, const vector3 &u, const vector3 &f, const vector3 &p); \
    matrix43_ol_cpp(const vector3 &pos, const matrix &rot); };
#define OL_REF_CHARACTER_INSTANCE struct character_instance_ol_cpp : character_instance { \
    character_instance_ol_cpp(ca_character *ch); character_instance_ol_cpp(); ~character_instance_ol_cpp(); };
#define OL_REF_SKELETON struct skeleton_ol_cpp : skeleton { \
    skeleton_ol_cpp(const char *filename, const char *name, bool is_state, int unused, bool root_rotation); \
    ~skeleton_ol_cpp(); };
#define OL_REF_CAMERA_SEQUENCE struct camera_sequence_ol_cpp : camera_sequence { camera_sequence_ol_cpp(int state); \
    ~camera_sequence_ol_cpp(); };
#define OL_REF_SPLINE struct spline_ol_cpp : spline { spline_ol_cpp(int n, const vector3 *pts); };

#endif // ENGINE_RUST_OBJECT_LIFE_REF_H
