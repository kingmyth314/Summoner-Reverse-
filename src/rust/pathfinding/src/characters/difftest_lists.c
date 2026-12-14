/* The differential test of the module characters (tools/rust-characters-difftest.mjs; not original code): the two
   living-list sentinels as plain zeroed storage under their C++ names (a namespace-scope variable's name is not
   mangled), so the test needs no Character constructor. The pool itself is the Rust's static. */
_Alignas(16) unsigned char living_list[2088];
_Alignas(16) unsigned char living_list_inactive[2088];
