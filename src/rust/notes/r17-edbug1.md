# r17-edbug1: the script editor's save bugs C220, C221, G220, G221, G222, G227 (round 17 step 6, 2026-12-25)

## 1. What may differ from the golden files (written before the first fix)

From the files each golden scenario writes (`golden-2026-12-23/editor/*/out`) and the retail tables. Everything not named here must stay byte-identical.

| Scenario | Writes | Bugs touched | Predicted |
|---|---|---|---|
| editor-actions-1, -2, -3, editor-c222, editor-console, editor-objects | `masad_script.tbl` | none: no `+Prop:`, no creature on another kind of navpoint in Masad | identical |
| editor-masad, editor-cancel | `masad_script.tbl`, `masad.tbl`, `level_items.tbl` | G221, G222, C221 (the writers run): the script defines all 37 `$Ambient:` names, the section holds one script | identical; the file trace may differ (order of close and delete) |
| editor-door-1, -2, -3 | `khosanilab_script.tbl` | none | identical |
| editor-town | `lenele1b_script.tbl` | none (`+Prop:` only in lenele2aa) | identical |
| editor-cutscene | `barbarian-intro_cscript.tbl` | G220 widened: a party member with **no** start navpoint | **differs:** Joseph's `+No create` record, lost in the original, is written |
| editor-cutscene-del | `barbarian-intro_cscript.tbl` | the same; every action of Joseph's is deleted | **differs:** the barbarian's record comes back (he is dead, so the loader skipped it); Joseph's stays gone |
| editor-c221 (not golden) | was: a `0.int` without end | C221 | **differs:** no file but the script, an error message |
