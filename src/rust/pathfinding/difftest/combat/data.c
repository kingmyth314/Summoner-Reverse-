/* The Rust port round 1, combat module: the C++ globals game/combat.cpp and modern/rust_combat.cpp read, for the
 * differential test (tools/rust-combat-difftest.mjs). Plain C so the definitions do not see the C++ declarations;
 * the names are the unmangled ones of the game (MinGW does not mangle namespace-scope variables). Sizes generous. */
#include <stdint.h>

_Alignas(16) unsigned char living_list[4096];          /* Character living_list (a sentinel) */
_Alignas(16) unsigned char materials[20 * 64];         /* material materials[MAX_MATERIALS] */
_Alignas(16) unsigned char spells[168 * 128];          /* spell_info spells[MAX_SPELLS] */
_Alignas(16) unsigned char skill_table[72 * 0x60];     /* skill_info skill_table[MAX_SKILLS] */
_Alignas(16) unsigned char Summoner_options[4096];     /* SummonerOptions Summoner_options */
char *localize_strings[4096];
char string_buffer[8192];
void *cur_character;
void *mp_local_player;
void *party_leader;
int game_flags;
int party_gold;
float reported_frametime;
int arg_type;
int calling_a_command_function;
int checking_status_for_command;
int doing_help_for_comand;
