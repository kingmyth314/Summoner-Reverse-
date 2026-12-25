// SummonerFixConfig - edits the [KeyBindings] section and the optional [Game] settings of summonerfix.ini
// next to this program.
// Pick an action, click "Change key..." and press the key you want for it. Changes are saved at once;
// a running Sum.exe with SummonerFix reloads them live. See docs/summonerfix/index.md.
#include <windows.h>
#include <commctrl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../summonerfix/keynames.h"
#include "../summonerfix/padmap.h"
#include "../summonerfix/screensize.h"

// The game's hard-coded key map (docs/sum-exe/controls.md). gameKey is the code the game reacts to.
typedef struct { unsigned short gameKey; const char *action; } Action;
static const Action k_actions[] = {
    {0x01, "Menu"},
    {0x02, "Quick slot 1"}, {0x03, "Quick slot 2"}, {0x04, "Quick slot 3"},
    {0x05, "Quick slot 4"}, {0x06, "Quick slot 5"}, {0x07, "Quick slot 6"},
    {0x0f, "Next party member (Shift: previous)"},
    {0x17, "Inventory"}, {0x13, "Status"}, {0x1f, "Skills"}, {0x2e, "Spells"},
    {0x32, "Map"}, {0x2d, "Interact with nearest"}, {0x39, "Pause"}, {0x3b, "Help"},
    {0x3f, "Select party member 1"}, {0x40, "Select party member 2"}, {0x41, "Select party member 3"},
    {0x42, "Select party member 4"}, {0x43, "Select party member 5"},
    {0x58, "Camera mode"},
    {0xcb, "Turn camera left"}, {0xcd, "Turn camera right"}, {0xc8, "Tilt camera up"}, {0xd0, "Tilt camera down"},
    {0x23, "H key action"}, {0x3c, "Options"},
    // Chain attacks: chain_attack_select (0x43c830) checks these keys while held when a chain is possible.
    // Binding a key here makes it act as that modifier everywhere (e.g. Shift+Tab, Ctrl+click).
    {0x2a, "Chain attack slot 1 (hold; also Shift)"},
    {0x1d, "Chain attack slot 2 (hold; also Ctrl)"},
    {0x38, "Chain attack slot 3 (hold; also Alt)"},
    {0x3a, "Chain attack slot 0 (hold)"},
    // Mouse buttons (KEY_MOUSE_BASE + 0/1/2). Right click starts chain attacks.
    {0x100, "Left click (move / attack)"},
    {0x101, "Right click (chain attack)"},
    {0x102, "Middle click (interact)"},
};
#define ACTION_COUNT (int)(sizeof k_actions / sizeof k_actions[0])

// SummonerFix's own hotkeys, stored as key names in [Game] (not remappings). Listed after the actions.
typedef struct { const char *iniKey, *def, *action; } Hotkey;
static const Hotkey k_hotkeys[] = {
    {"SpeedKey", "F11", "Fast mode on/off (or hold)  [SummonerFix]"},
    {"ConfigKey", "F10", "Open this window while playing  [SummonerFix]"},
};
#define HOTKEY_COUNT (int)(sizeof k_hotkeys / sizeof k_hotkeys[0])
#define ROW_COUNT (ACTION_COUNT + HOTKEY_COUNT)

enum { ID_LIST = 100, ID_CHANGE, ID_CLEAR, ID_RESET, ID_CLOSE, ID_STATUS, ID_SKIPMOVIES, ID_ZOOM, ID_INTERACT, ID_CONTAINER, ID_APPLY, ID_SPEEDTOGGLE,
       ID_CONSOLE_CMD, ID_CONSOLE_BIND, ID_FIXALL, ID_FIXLIST, ID_FIXSAVE, ID_FIXCLOSE, ID_TENTACLE, ID_TENTCHANCE,
       ID_PADOPEN, ID_PADENABLED, ID_PADSAVE, ID_PADRESET, ID_PADCLOSE,
       ID_EXPOPEN, ID_EXPAUTOSAVE, ID_EXPLEVEL, ID_EXPVSYNC, ID_EXPHIRES, ID_EXPREVERB, ID_EXPLOG, ID_EXPSAVE, ID_EXPRESET, ID_EXPCLOSE,
       ID_DISPOPEN, ID_DISPRENDER, ID_DISPOUTPUT, ID_DISPSIZE, ID_DISPWIN, ID_DISPMENUS, ID_DISPHUD, ID_DISPPANELS,
       ID_DISPSCALE, ID_DISPSHARP, ID_DISPSAVE, ID_DISPRESET, ID_DISPCLOSE, ID_CHEATOPEN, ID_DISPFOV, ID_DISPBADGE, ID_DISPEXCL, ID_DISPAA, ID_DISPUISCALE };

// [ConsoleKeys] Key=command entries (keys that run a developer console command). Shown as list rows after the
// hotkeys; Change key / Clear work on them, and "Bind key..." adds one for the command typed in the box.
#define MAX_CONSOLE_KEYS 64
#define NEW_CONSOLE_ROW 100000 // g_capturing value while waiting for the key of a new console binding
typedef struct { char key[32]; char cmd[96]; } ConsoleKey;
static ConsoleKey g_ck[MAX_CONSOLE_KEYS];
static int g_ckCount;
static char g_pendingCmd[96];

// Optional [Game] settings (src/summonerfix/gameopts.c), read once at game start. Empty = the game's own value.
typedef struct { int id; const char *iniKey, *label, *hint; } NumOption;
static const NumOption k_numOptions[] = {
    {ID_ZOOM, "CameraZoomMax", "Camera zoom-out limit:", "(standard game is 1)"},
    {ID_INTERACT, "InteractRange", "Talk / use range:", "(standard game is 5)"},
    {ID_CONTAINER, "ContainerRange", "Container open range:", "(standard game is 5)"},
};
#define NUM_OPTION_COUNT (int)(sizeof k_numOptions / sizeof k_numOptions[0])

// [Fixes] Key=0|1 (src/summonerfix/bugfix.c FixOn): fixes for original-game bugs, default on, read at game start.
// [Fixes] Enabled=0 turns them all off at once (the main window's checkbox); the second window (Choose fixes...)
// switches single fixes.
#define ID_FIX0 300
typedef struct { const char *iniKey, *label; } FixOption;
// Off unless ticked (SummonerFix's FixOptIn, 2026-11-10): fixes whose intent or look the owner has not settled.
static const char *const k_optInFixes[] = {"DamageDice", "ShadowSizes"};
static int FixDefault(const char *key)
{
    for (int i = 0; i < (int)(sizeof k_optInFixes / sizeof k_optInFixes[0]); i++)
        if (!strcmp(k_optInFixes[i], key))
            return 0;
    return 1;
}
static const FixOption k_fixes[] = {
    {"RobeOfRestoration", "Robe of Restoration heals its wearer"},
    {"WorldSoundVolume", "World sounds follow the volume slider"},
    {"OpenGLTextures", "Full textures on a fresh install"},
    {"MetalHitEffects", "Hit effects on metal golems"},
    {"PopupRowOffset", "Popup rows light up under the cursor"},
    {"SaveOverwriteQuestion", "Ask before overwriting a save"},
    {"PhoenixInferno", "Phoenix Inferno hits each member once"},
    {"LuminarBeamTarget", "No Luminar beam crash"},
    {"SummonStashNoMove", "No Mist Elemental crash at cutscenes"},
    {"SummonKeepsLeader", "Control stays when a summon goes"},
    {"SpellRecoveryTimes", "Spell cooldowns from spells.tbl"},
    {"GoldPileAmount", "Gold piles keep their amount on load"},
    {"MessageBoxPause", "Warnings keep the game paused"},
    {"CanisTenGold", "Canis takes 10 gold, as offered"},
    {"AiBlessCount", "AI healer counts members once"},
    {"AreaCasterGone", "Fire walls burn after a caster goes"},
    {"SupportAiTarget", "Support AI keeps its chosen enemy"},
    {"DetectionCone", "Summons notice enemies ahead"},
    {"LeechDrain", "Leech drains HP"},
    {"ConversationHover", "Conversation more/end hover"},
    {"SaveListThumbnail", "Scrolled save list pictures"},
    {"ZaneEncounter", "Zane's encounters as intended"},
    {"TriggeredShow", "King of Talas appears in Saanavarh"},
    {"MountedRiders", "AI sees mounted Phoenix / Ghost"},
    {"BossMusic", "Boss music starts and ends"},
    {"RingSixtyThousand", "Ring summons from 60,000 power"},
    {"MapLabelLimit", "33rd map label is refused"},
    {"ShopCategoryButtons", "Shop sell list category buttons"},
    {"InventoryCategoryButtons", "Identify list category buttons"},
    {"AmbientSounds", "Ambient sounds survive level changes"},
    {"PickupScrollbar", "Container scrollbar stays in its track"},
    {"EdgeTurnAfterDrag", "No edge turn right after a drag"},
    {"LootHighlightColour", "Loot flashes pale gold, not yellow"},
    {"KnockDownMessage", "No \"Knocked Down!\" while casting"},
    {"LongInstallPath", "Game folder with a long path starts"},
    {"EffectSlotSpell", "AI fireball not blocked by old effects"},
    {"AreaSpellDistances", "Enemy area spells use real distances"},
    {"SpellHitSoundPosition", "Spell hit sounds where spells land"},
    {"MapLabelsFull", "Map label edits saved at 128 labels"},
    {"SupportSpellPick", "AI healers heal when they should"},
    {"PrimarySoundBuffer", "No crash when 3D sound fails"},
    {"QpcFrequency", "Normal speed with a 4+ GHz timer"},
    {"ScreenshotNumbers", "Screenshots never overwrite each other"},
    {"EffectSearchGuard", "No crash in the Masad tutorial step"},
    {"BossAnchorsAlive", "Murod leaps beside living heroes only"},
    {"MurodBackBiteTimer", "Murod Oni back bite on its 5 s timer"},
    {"BossSpellInRange", "Boss poison/fear only when in reach"},
    {"SerpentSleepTest", "Serpent checks its new target asleep"},
    {"LiangshanWave4", "Liangshan: Wentao waits for wave 3"},
    {"AimedAttackSkill", "Aimed attacks use the attacker's skill"},
    {"GoldPilesSaved", "More than 32 gold piles are saved"},
    {"BossHeight", "Tall bosses: bar and clicks at full height"},
    {"ClickRadius", "Click radius not squared (closer clicks)"},
    {"HotButtonHighlight", "Number-key hot buttons light 100 ms"},
    {"ComputerSpeedDefault", "Launcher Speed tab sets the details"},
    {"DamageDice", "Damage dice 1 to die (off: as shipped)"},
    {"ShadowSizes", "Shadow sizes from shadows.tbl (trial)"},
    {"MovieSurfaceFormat", "Movies in windowed Direct3D"},
};
#define FIX_COUNT (int)(sizeof k_fixes / sizeof k_fixes[0])
// The fixes that are off unless turned on (the owner kept these bugs; src/summonerfix/bugfix.c FixDefault).
static int FixDefaultOn(const char *key)
{
    return strcmp(key, "BossHeight") && strcmp(key, "ClickRadius");
}

static char g_ini[MAX_PATH];
static Bindings g_b; // physical key/button -> game key/button
static HWND g_wnd, g_list, g_status, g_fixWnd, g_padWnd, g_expWnd;
static HHOOK g_hook, g_mouseHook;
static int g_capturing = -1; // action row waiting for a key

static void SetStatus(const char *fmt, ...)
{
    char buf[256];
    va_list ap;
    va_start(ap, fmt);
    _vsnprintf(buf, sizeof buf, fmt, ap);
    va_end(ap);
    buf[sizeof buf - 1] = 0;
    SetWindowTextA(g_status, buf);
}

static void Load(void)
{
    static char section[8192];
    DWORD len = GetPrivateProfileSectionA("KeyBindings", section, sizeof section, g_ini);
    if (!len)
        section[0] = section[1] = 0;
    KeyParseSection(section, &g_b, NULL);
}

static void Save(void)
{
    static char buf[8192];
    char *p = buf, a[8], b[8];
    p += sprintf(p, "; PhysicalKey=GameKey, written by SummonerFixConfig") + 1;
    for (int i = 0; i < 256; i++) {
        if (g_b.keyMouse[i] >= 0)
            p += sprintf(p, "%s=%s", KeyNameOf(i, a, sizeof a), KeyNameOf(KEY_MOUSE_BASE + g_b.keyMouse[i], b, sizeof b)) + 1;
        else if (g_b.map[i] != i)
            p += sprintf(p, "%s=%s", KeyNameOf(i, a, sizeof a), KeyNameOf(g_b.map[i], b, sizeof b)) + 1;
    }
    for (int m = 0; m < KEY_MOUSE_COUNT; m++)
        if (g_b.mouseTo[m] >= 0)
            p += sprintf(p, "%s=%s", KeyNameOf(KEY_MOUSE_BASE + m, a, sizeof a), KeyNameOf(g_b.mouseTo[m], b, sizeof b)) + 1;
    *p = 0;
    if (!WritePrivateProfileSectionA("KeyBindings", buf, g_ini))
        SetStatus("Could not write %s (error %lu)", g_ini, GetLastError());
}

static void LoadConsoleKeys(void)
{
    static char section[8192];
    DWORD len = GetPrivateProfileSectionA("ConsoleKeys", section, sizeof section, g_ini);
    g_ckCount = 0;
    for (char *line = section; len && *line && g_ckCount < MAX_CONSOLE_KEYS; line += strlen(line) + 1) {
        char *eq = strchr(line, '=');
        if (!eq || *line == ';' || eq == line || !eq[1] || (size_t)(eq - line) >= sizeof g_ck[0].key)
            continue;
        memcpy(g_ck[g_ckCount].key, line, (size_t)(eq - line));
        g_ck[g_ckCount].key[eq - line] = 0;
        lstrcpynA(g_ck[g_ckCount].cmd, eq + 1, sizeof g_ck[0].cmd);
        g_ckCount++;
    }
}

static void SaveConsoleKeys(void)
{
    static char buf[8192];
    char *p = buf;
    p += sprintf(p, "; Key=command, written by SummonerFixConfig (commands: docs/sum-exe/console.md)") + 1;
    for (int i = 0; i < g_ckCount; i++)
        p += sprintf(p, "%s=%s", g_ck[i].key, g_ck[i].cmd) + 1;
    *p = 0;
    if (!WritePrivateProfileSectionA("ConsoleKeys", buf, g_ini))
        SetStatus("Could not write %s (error %lu)", g_ini, GetLastError());
}

// What a physical key or mouse button does now (a game key/button code), or -1 if nothing.
static int TargetOf(int physical)
{
    if (physical >= KEY_MOUSE_BASE) {
        int t = g_b.mouseTo[physical - KEY_MOUSE_BASE];
        return t >= 0 ? t : (physical < KEY_MOUSE_BASE + 3 ? physical : -1);
    }
    if (g_b.keyMouse[physical] >= 0)
        return KEY_MOUSE_BASE + g_b.keyMouse[physical];
    return g_b.map[physical];
}

static void AppendName(char *out, size_t size, int code)
{
    char tmp[8];
    if (out[0])
        strncat(out, ", ", size - strlen(out) - 1);
    strncat(out, KeyNameOf(code, tmp, sizeof tmp), size - strlen(out) - 1);
}

// Text of the extra keys/buttons that do a game action ("E, Mouse4"), or "" if none.
static void BoundKeys(int gameKey, char *out, size_t size)
{
    out[0] = 0;
    for (int i = 0; i < KEY_MOUSE_BASE + KEY_MOUSE_COUNT; i++) {
        if (i == gameKey || (i >= 256 && i < KEY_MOUSE_BASE))
            continue;
        if (TargetOf(i) == gameKey)
            AppendName(out, size, i);
    }
}

static void Unbind(int physical)
{
    if (physical >= KEY_MOUSE_BASE) {
        g_b.mouseTo[physical - KEY_MOUSE_BASE] = -1;
    } else {
        g_b.map[physical] = (unsigned char)physical;
        g_b.keyMouse[physical] = -1;
    }
}

static const char *RowLabel(int row)
{
    static char label[128];
    if (row == NEW_CONSOLE_ROW) {
        snprintf(label, sizeof label, "console command \"%s\"", g_pendingCmd);
        return label;
    }
    if (row >= ROW_COUNT) {
        snprintf(label, sizeof label, "Console: %s", g_ck[row - ROW_COUNT].cmd);
        return label;
    }
    return row < ACTION_COUNT ? k_actions[row].action : k_hotkeys[row - ACTION_COUNT].action;
}

static void HotkeyValue(int h, char *out, DWORD size)
{
    GetPrivateProfileStringA("Game", k_hotkeys[h].iniKey, k_hotkeys[h].def, out, size, g_ini);
}

static void SetHotkey(int h, const char *value)
{
    if (!WritePrivateProfileStringA("Game", k_hotkeys[h].iniKey, value, g_ini))
        SetStatus("Could not write %s (error %lu)", g_ini, GetLastError());
}

static const char *ActionUsing(int key)
{
    for (int i = 0; i < ACTION_COUNT; i++)
        if (k_actions[i].gameKey == key)
            return k_actions[i].action;
    return NULL;
}

static void Refresh(void)
{
    char def[16], extra[128], tmp[8];
    for (int i = 0; i < ACTION_COUNT; i++) {
        int k = k_actions[i].gameKey;
        snprintf(def, sizeof def, "%s%s", KeyNameOf(k, tmp, sizeof tmp), TargetOf(k) != k ? " (moved)" : "");
        BoundKeys(k, extra, sizeof extra);
        ListView_SetItemText(g_list, i, 1, def);
        ListView_SetItemText(g_list, i, 2, extra);
    }
    for (int h = 0; h < HOTKEY_COUNT; h++) {
        char v[32];
        HotkeyValue(h, v, sizeof v);
        ListView_SetItemText(g_list, ACTION_COUNT + h, 1, v);
        ListView_SetItemText(g_list, ACTION_COUNT + h, 2, "");
    }
    // Console-key rows: rebuilt each time (their number changes).
    while (ListView_GetItemCount(g_list) > ROW_COUNT)
        ListView_DeleteItem(g_list, ROW_COUNT);
    for (int i = 0; i < g_ckCount; i++) {
        LVITEMA it;
        ZeroMemory(&it, sizeof it);
        it.mask = LVIF_TEXT;
        it.iItem = ROW_COUNT + i;
        it.pszText = (char *)RowLabel(ROW_COUNT + i);
        ListView_InsertItem(g_list, &it);
        ListView_SetItemText(g_list, ROW_COUNT + i, 1, g_ck[i].key);
        ListView_SetItemText(g_list, ROW_COUNT + i, 2, "[ConsoleKeys]");
    }
}

static int ConsoleKeyIndex(const char *key)
{
    for (int i = 0; i < g_ckCount; i++)
        if (!_stricmp(g_ck[i].key, key))
            return i;
    return -1;
}

// A console binding gets its key: a new entry (NEW_CONSOLE_ROW) or a changed key for an existing row.
static void AssignConsole(int row, int physical)
{
    char name[32]; // as ConsoleKey.key: "PageDown" and "Backspace" are longer than 7 letters (cut until 2026-12-25)
    if (physical >= KEY_MOUSE_BASE) {
        SetStatus("Console-command keys must be keyboard keys.");
        return;
    }
    { char tmp[8]; lstrcpynA(name, KeyNameOf(physical, tmp, sizeof tmp), sizeof name); } // KeyNameOf returns a table string for named keys
    int other = ConsoleKeyIndex(name);
    if (row == NEW_CONSOLE_ROW) {
        if (other >= 0) {
            lstrcpynA(g_ck[other].cmd, g_pendingCmd, sizeof g_ck[0].cmd);
        } else if (g_ckCount < MAX_CONSOLE_KEYS) {
            lstrcpynA(g_ck[g_ckCount].key, name, sizeof g_ck[0].key);
            lstrcpynA(g_ck[g_ckCount].cmd, g_pendingCmd, sizeof g_ck[0].cmd);
            g_ckCount++;
        } else {
            SetStatus("Too many console keys (at most %d).", MAX_CONSOLE_KEYS);
            return;
        }
    } else {
        int i = row - ROW_COUNT;
        if (other >= 0 && other != i) { // the key already ran another command: that binding moves to this key
            g_ck[other] = g_ck[--g_ckCount];
            if (i == g_ckCount)
                i = other;
        }
        lstrcpynA(g_ck[i].key, name, sizeof g_ck[0].key);
    }
    SaveConsoleKeys();
    Refresh();
    const char *game = ActionUsing(TargetOf(physical));
    if (game)
        SetStatus("%s now runs the console command (it still also does \"%s\" in the game). Saved.", name, game);
    else
        SetStatus("%s now runs the console command. Saved.", name);
}

static void StopCapture(void)
{
    if (g_hook)
        UnhookWindowsHookEx(g_hook);
    if (g_mouseHook)
        UnhookWindowsHookEx(g_mouseHook);
    g_hook = g_mouseHook = NULL;
    g_capturing = -1;
    SetWindowTextA(GetDlgItem(g_wnd, ID_CHANGE), "&Change key...");
}

static void Assign(int row, int physical)
{
    char name[32]; // as ConsoleKey.key: "PageDown" and "Backspace" are longer than 7 letters (cut until 2026-12-25)
    { char tmp[8]; lstrcpynA(name, KeyNameOf(physical, tmp, sizeof tmp), sizeof name); } // KeyNameOf returns a table string for named keys
    if (row >= ROW_COUNT) {
        AssignConsole(row, physical);
        return;
    }
    if (row >= ACTION_COUNT) {
        int h = row - ACTION_COUNT;
        if (physical >= KEY_MOUSE_BASE) {
            SetStatus("SummonerFix hotkeys must be keyboard keys.");
            return;
        }
        SetHotkey(h, name);
        Refresh();
        const char *other = ActionUsing(TargetOf(physical));
        if (other)
            SetStatus("%s now does \"%s\" (it still also does \"%s\" in the game). Saved.", name, k_hotkeys[h].action, other);
        else
            SetStatus("%s now does \"%s\". Saved.", name, k_hotkeys[h].action);
        return;
    }
    const Action *a = &k_actions[row];
    if (physical == a->gameKey) {
        SetStatus("%s is already the default key for %s.", name, a->action);
        return;
    }
    if (!BindingsSet(&g_b, physical, a->gameKey)) {
        SetStatus("Mouse4/Mouse5 can't be used as \"%s\" (the game has no side buttons).", a->action);
        return;
    }
    const char *other = ActionUsing(physical); // what physical did before (NULL for side buttons)
    Save();
    Refresh();
    if (other)
        SetStatus("%s now does \"%s\" (it no longer does \"%s\"). Saved.", name, a->action, other);
    else
        SetStatus("%s now does \"%s\". Saved.", name, a->action);
}

// Thread mouse hook: a mouse button pressed while capturing is the new binding (a left click on the
// Cancel button still cancels).
static LRESULT CALLBACK MouseHook(int code, WPARAM wp, LPARAM lp)
{
    if (code == HC_ACTION && g_capturing >= 0) {
        MOUSEHOOKSTRUCTEX *m = (MOUSEHOOKSTRUCTEX *)lp;
        int button = -1;
        if (wp == WM_LBUTTONDOWN && ((MOUSEHOOKSTRUCT *)lp)->hwnd != GetDlgItem(g_wnd, ID_CHANGE))
            button = 0;
        else if (wp == WM_RBUTTONDOWN)
            button = 1;
        else if (wp == WM_MBUTTONDOWN)
            button = 2;
        else if (wp == WM_XBUTTONDOWN)
            button = HIWORD(m->mouseData) == XBUTTON1 ? 3 : 4;
        if (button >= 0) {
            int row = g_capturing;
            StopCapture();
            Assign(row, KEY_MOUSE_BASE + button);
            return 1;
        }
    }
    return CallNextHookEx(g_mouseHook, code, wp, lp);
}

// Thread keyboard hook: catches the next key press while capturing, whatever control has focus.
static LRESULT CALLBACK KeyHook(int code, WPARAM wp, LPARAM lp)
{
    if (code == HC_ACTION && g_capturing >= 0 && !(lp & 0x80000000)) { // key down
        int scan = (int)((lp >> 16) & 0xff) | ((lp & 0x01000000) ? 0x80 : 0);
        int row = g_capturing;
        StopCapture();
        if (scan)
            Assign(row, scan);
        return 1; // swallow it
    }
    return CallNextHookEx(g_hook, code, wp, lp);
}

static int SelectedRow(void)
{
    return ListView_GetNextItem(g_list, -1, LVNI_SELECTED);
}

static void StartCapture(void)
{
    int row = SelectedRow();
    if (row < 0) {
        SetStatus("Select an action first.");
        return;
    }
    if (g_capturing >= 0) {
        StopCapture();
        SetStatus("Cancelled.");
        return;
    }
    g_capturing = row;
    g_hook = SetWindowsHookExA(WH_KEYBOARD, KeyHook, NULL, GetCurrentThreadId());
    g_mouseHook = SetWindowsHookExA(WH_MOUSE, MouseHook, NULL, GetCurrentThreadId());
    SetWindowTextA(GetDlgItem(g_wnd, ID_CHANGE), "&Cancel");
    SetStatus("Press the key or mouse button you want for \"%s\"...", RowLabel(row));
}

// "Bind key...": waits for the key that should run the command typed in the console-command box.
static void StartConsoleBind(void)
{
    if (g_capturing >= 0) {
        StopCapture();
        SetStatus("Cancelled.");
        return;
    }
    GetDlgItemTextA(g_wnd, ID_CONSOLE_CMD, g_pendingCmd, sizeof g_pendingCmd);
    if (!g_pendingCmd[0]) {
        SetStatus("Type a console command first (for example: add_gold 1000).");
        return;
    }
    g_capturing = NEW_CONSOLE_ROW;
    g_hook = SetWindowsHookExA(WH_KEYBOARD, KeyHook, NULL, GetCurrentThreadId());
    SetWindowTextA(GetDlgItem(g_wnd, ID_CHANGE), "&Cancel");
    SetStatus("Press the key that should run %s...", RowLabel(NEW_CONSOLE_ROW));
}

static void ClearRow(void)
{
    int row = SelectedRow();
    if (row < 0) {
        SetStatus("Select an action first.");
        return;
    }
    if (row >= ROW_COUNT) {
        int i = row - ROW_COUNT;
        char cmd[96];
        lstrcpynA(cmd, g_ck[i].cmd, sizeof cmd);
        for (int j = i; j + 1 < g_ckCount; j++)
            g_ck[j] = g_ck[j + 1];
        g_ckCount--;
        SaveConsoleKeys();
        Refresh();
        SetStatus("Removed the console key for \"%s\". Saved.", cmd);
        return;
    }
    if (row >= ACTION_COUNT) {
        SetHotkey(row - ACTION_COUNT, "none");
        Refresh();
        SetStatus("\"%s\" is now off. Saved.", RowLabel(row));
        return;
    }
    int k = k_actions[row].gameKey, n = 0;
    for (int i = 0; i < KEY_MOUSE_BASE + KEY_MOUSE_COUNT; i++) {
        if (i == k || (i >= 256 && i < KEY_MOUSE_BASE) || TargetOf(i) != k)
            continue;
        Unbind(i);
        n++;
    }
    Save();
    Refresh();
    SetStatus(n ? "Removed the extra keys for \"%s\". Saved." : "\"%s\" has no extra keys.", k_actions[row].action);
}

static void ResetAll(void)
{
    if (MessageBoxA(g_wnd, "Remove all custom key bindings and restore the F10/F11 hotkeys?", "SummonerFix", MB_YESNO | MB_ICONQUESTION) != IDYES)
        return;
    BindingsReset(&g_b);
    Save();
    for (int h = 0; h < HOTKEY_COUNT; h++)
        SetHotkey(h, k_hotkeys[h].def);
    Refresh();
    SetStatus("All keys are back to the defaults. Saved.");
}

static void LoadOptions(void)
{
    CheckDlgButton(g_wnd, ID_SKIPMOVIES, GetPrivateProfileIntA("Game", "SkipIntroMovies", 0, g_ini) ? BST_CHECKED : BST_UNCHECKED);
    char mode[16];
    GetPrivateProfileStringA("Game", "SpeedMode", "Toggle", mode, sizeof mode, g_ini);
    CheckDlgButton(g_wnd, ID_SPEEDTOGGLE, _stricmp(mode, "Hold") ? BST_CHECKED : BST_UNCHECKED);
    for (int i = 0; i < NUM_OPTION_COUNT; i++) {
        char v[32];
        GetPrivateProfileStringA("Game", k_numOptions[i].iniKey, "", v, sizeof v, g_ini);
        SetDlgItemTextA(g_wnd, k_numOptions[i].id, v);
    }
    CheckDlgButton(g_wnd, ID_FIXALL, GetPrivateProfileIntA("Fixes", "Enabled", 1, g_ini) ? BST_CHECKED : BST_UNCHECKED);
    CheckDlgButton(g_wnd, ID_TENTACLE, GetPrivateProfileIntA("Experimental", "TentacleGrab", 0, g_ini) ? BST_CHECKED : BST_UNCHECKED);
    char chance[16];
    GetPrivateProfileStringA("Experimental", "TentacleGrabChance", "10", chance, sizeof chance, g_ini);
    SetDlgItemTextA(g_wnd, ID_TENTCHANCE, chance);
}

static void ApplyOptions(void)
{
    WritePrivateProfileStringA("Game", "SkipIntroMovies", IsDlgButtonChecked(g_wnd, ID_SKIPMOVIES) ? "1" : "0", g_ini);
    WritePrivateProfileStringA("Game", "SpeedMode", IsDlgButtonChecked(g_wnd, ID_SPEEDTOGGLE) ? "Toggle" : "Hold", g_ini);
    for (int i = 0; i < NUM_OPTION_COUNT; i++) {
        char v[32];
        GetDlgItemTextA(g_wnd, k_numOptions[i].id, v, sizeof v);
        if (v[0] && atof(v) <= 0) {
            SetStatus("\"%s\" must be a positive number, or empty for the game's own value.", k_numOptions[i].iniKey);
            return;
        }
        WritePrivateProfileStringA("Game", k_numOptions[i].iniKey, v, g_ini);
    }
    WritePrivateProfileStringA("Fixes", "Enabled", IsDlgButtonChecked(g_wnd, ID_FIXALL) ? "1" : "0", g_ini);
    char chance[16];
    GetDlgItemTextA(g_wnd, ID_TENTCHANCE, chance, sizeof chance);
    int c = atoi(chance);
    if (c < 0 || c > 100 || !chance[0]) {
        SetStatus("\"Grab chance\" must be a number from 0 to 100.");
        return;
    }
    WritePrivateProfileStringA("Experimental", "TentacleGrab", IsDlgButtonChecked(g_wnd, ID_TENTACLE) ? "1" : "0", g_ini);
    WritePrivateProfileStringA("Experimental", "TentacleGrabChance", chance, g_ini);
    SetStatus("Options saved. The speed key mode applies at once; the others the next time the game starts.");
}

static HWND Label(HWND parent, const char *text, int x, int y, int w)
{
    HWND l = CreateWindowA("STATIC", text, WS_CHILD | WS_VISIBLE, x, y, w, 16, parent, NULL, NULL, NULL);
    SendMessageA(l, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
    return l;
}

static HWND Button(HWND parent, int id, const char *text, int x, int y, int w)
{
    HWND b = CreateWindowA("BUTTON", text, WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON, x, y, w, 28, parent,
                           (HMENU)(INT_PTR)id, NULL, NULL);
    SendMessageA(b, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
    return b;
}

// The "Choose fixes" window: one checkbox per [Fixes] key, saved with its own Save button.
// Two columns of check boxes, filled top to bottom.
#define FIX_COL_W 300
#define FIX_ROWS ((FIX_COUNT + 1) / 2)
#define FIX_WND_W (2 * FIX_COL_W + 20)
static LRESULT CALLBACK FixWndProc(HWND w, UINT msg, WPARAM wp, LPARAM lp)
{
    (void)lp;
    switch (msg) {
    case WM_CREATE: {
        Label(w, "Fixes for bugs in the original game. Unticked = as the", 10, 10, FIX_WND_W - 20);
        Label(w, "original game. Read when the game starts.", 10, 26, FIX_WND_W - 20);
        for (int i = 0; i < FIX_COUNT; i++) {
            HWND fc = CreateWindowA("BUTTON", k_fixes[i].label, WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                                    10 + (i / FIX_ROWS) * FIX_COL_W, 50 + (i % FIX_ROWS) * 20, FIX_COL_W - 10, 20, w, (HMENU)(INT_PTR)(ID_FIX0 + i), NULL, NULL);
            SendMessageA(fc, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
            CheckDlgButton(w, ID_FIX0 + i, GetPrivateProfileIntA("Fixes", k_fixes[i].iniKey, FixDefault(k_fixes[i].iniKey) && FixDefaultOn(k_fixes[i].iniKey), g_ini) ? BST_CHECKED : BST_UNCHECKED);
        }
        int y = 56 + FIX_ROWS * 20;
        if (!IsDlgButtonChecked(g_wnd, ID_FIXALL))
            Label(w, "\"Fix bugs in the original game\" is off: none apply.", 10, y, FIX_WND_W - 20);
        Button(w, ID_FIXSAVE, "&Save", 10, y + 22, 100);
        Button(w, ID_FIXCLOSE, "Close", 120, y + 22, 100);
        return 0;
    }
    case WM_COMMAND:
        if (LOWORD(wp) == ID_FIXSAVE) {
            for (int i = 0; i < FIX_COUNT; i++)
                WritePrivateProfileStringA("Fixes", k_fixes[i].iniKey, IsDlgButtonChecked(w, ID_FIX0 + i) ? "1" : "0", g_ini);
            SetStatus("Bug fix choices saved. They apply the next time the game starts.");
            DestroyWindow(w);
        } else if (LOWORD(wp) == ID_FIXCLOSE) {
            DestroyWindow(w);
        }
        return 0;
    case WM_DESTROY:
        g_fixWnd = NULL;
        return 0;
    }
    return DefWindowProcA(w, msg, wp, lp);
}

static void OpenFixWindow(void)
{
    if (g_fixWnd) {
        SetForegroundWindow(g_fixWnd);
        return;
    }
    RECT r = {0, 0, FIX_WND_W, 56 + FIX_ROWS * 20 + 60};
    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    AdjustWindowRect(&r, style, FALSE);
    RECT m;
    GetWindowRect(g_wnd, &m);
    g_fixWnd = CreateWindowExA(WS_EX_TOPMOST, "SummonerFixFixes", "SummonerFix - Bug fixes", style, m.left + 40, m.top + 40,
                               r.right - r.left, r.bottom - r.top, g_wnd, NULL, GetModuleHandleA(NULL), NULL);
    ShowWindow(g_fixWnd, SW_SHOW);
}

// The "Controller" window: [Controller] (src/summonerfix/controller.c), read when the game starts. The numbers and
// one edit box per input (a game key name, MouseLeft/MouseRight/MouseMiddle or none), saved with its own Save button.
#define ID_PADNUM0 400
#define ID_PADMAP0 420
typedef struct { const char *iniKey, *label; int def, lo, hi; } PadNumber;
static const PadNumber k_padNumbers[] = {
    {"DeadZone", "Left stick dead zone (of 32767):", PAD_DEF_DEADZONE, 0, 30000},
    {"CursorSpeed", "Cursor speed (game px/s):", PAD_DEF_CURSOR_SPEED, 50, 5000},
    {"CameraThreshold", "Right stick camera push (of 32767):", PAD_DEF_CAMERA_THRESHOLD, 1000, 32000},
    {"TriggerThreshold", "Trigger press (of 255):", PAD_DEF_TRIGGER_THRESHOLD, 1, 254},
};
#define PAD_NUMBER_COUNT (int)(sizeof k_padNumbers / sizeof k_padNumbers[0])
#define PAD_COL_W 340
#define PAD_ROWS ((PAD_INPUT_COUNT + 1) / 2)
#define PAD_MAP_Y 132
#define PAD_WND_W (2 * PAD_COL_W + 20)
#define PAD_WND_H (PAD_MAP_Y + PAD_ROWS * 26 + 50)

static void PadFill(HWND w, BOOL defaults)
{
    CheckDlgButton(w, ID_PADENABLED, !defaults && GetPrivateProfileIntA("Controller", "Enabled", 0, g_ini) ? BST_CHECKED : BST_UNCHECKED);
    for (int i = 0; i < PAD_NUMBER_COUNT; i++) {
        char v[16];
        snprintf(v, sizeof v, "%d", defaults ? k_padNumbers[i].def : (int)GetPrivateProfileIntA("Controller", k_padNumbers[i].iniKey, k_padNumbers[i].def, g_ini));
        SetDlgItemTextA(w, ID_PADNUM0 + i, v);
    }
    for (int i = 0; i < PAD_INPUT_COUNT; i++) {
        char v[32];
        if (defaults)
            lstrcpynA(v, k_padInputs[i].def, sizeof v);
        else
            GetPrivateProfileStringA("Controller", k_padInputs[i].iniKey, k_padInputs[i].def, v, sizeof v, g_ini);
        SetDlgItemTextA(w, ID_PADMAP0 + i, v);
    }
}

static BOOL PadSave(HWND w)
{
    char v[32];
    for (int i = 0; i < PAD_NUMBER_COUNT; i++) {
        GetDlgItemTextA(w, ID_PADNUM0 + i, v, sizeof v);
        int n = atoi(v);
        if (!v[0] || n < k_padNumbers[i].lo || n > k_padNumbers[i].hi) {
            MessageBoxA(w, "A number is out of range; nothing was saved.", k_padNumbers[i].label, MB_OK | MB_ICONWARNING);
            return FALSE;
        }
    }
    for (int i = 0; i < PAD_INPUT_COUNT; i++) {
        GetDlgItemTextA(w, ID_PADMAP0 + i, v, sizeof v);
        int code = v[0] && _stricmp(v, "none") ? KeyParse(v) : 0;
        if (code < 0 || code >= KEY_MOUSE_BASE + 3) {
            char msg[128];
            snprintf(msg, sizeof msg, "\"%s\" for %s is not a game key, MouseLeft, MouseRight, MouseMiddle or none; nothing was saved.", v,
                     k_padInputs[i].iniKey);
            MessageBoxA(w, msg, "SummonerFix - Controller", MB_OK | MB_ICONWARNING);
            return FALSE;
        }
    }
    WritePrivateProfileStringA("Controller", "Enabled", IsDlgButtonChecked(w, ID_PADENABLED) ? "1" : "0", g_ini);
    for (int i = 0; i < PAD_NUMBER_COUNT; i++) {
        GetDlgItemTextA(w, ID_PADNUM0 + i, v, sizeof v);
        snprintf(v, sizeof v, "%d", atoi(v));
        WritePrivateProfileStringA("Controller", k_padNumbers[i].iniKey, v, g_ini);
    }
    for (int i = 0; i < PAD_INPUT_COUNT; i++) {
        GetDlgItemTextA(w, ID_PADMAP0 + i, v, sizeof v);
        WritePrivateProfileStringA("Controller", k_padInputs[i].iniKey, v[0] ? v : "none", g_ini);
    }
    return TRUE;
}

static HWND PadEdit(HWND parent, int id, int x, int y, int width)
{
    HWND e = CreateWindowExA(WS_EX_CLIENTEDGE, "EDIT", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL, x, y, width, 22, parent,
                             (HMENU)(INT_PTR)id, NULL, NULL);
    SendMessageA(e, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
    return e;
}

static LRESULT CALLBACK PadWndProc(HWND w, UINT msg, WPARAM wp, LPARAM lp)
{
    switch (msg) {
    case WM_CREATE: {
        Label(w, "An XInput (Xbox-style) controller drives the mouse and keys. OpenGL renderer only; read when the game", 10, 10, PAD_WND_W - 20);
        Label(w, "starts. Keys are the game's own (key bindings do not change them). Xbox-style pads work; a PS5 DualSense does not.", 10, 26, PAD_WND_W - 20);
        HWND cb = CreateWindowA("BUTTON", "Use a controller", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 10, 48, 200, 20, w,
                                (HMENU)(INT_PTR)ID_PADENABLED, NULL, NULL);
        SendMessageA(cb, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        for (int i = 0; i < PAD_NUMBER_COUNT; i++) {
            int x = 10 + (i % 2) * PAD_COL_W, y = 76 + (i / 2) * 26;
            Label(w, k_padNumbers[i].label, x, y + 3, 200);
            PadEdit(w, ID_PADNUM0 + i, x + 205, y, 60);
        }
        for (int i = 0; i < PAD_INPUT_COUNT; i++) {
            int x = 10 + (i / PAD_ROWS) * PAD_COL_W, y = PAD_MAP_Y + (i % PAD_ROWS) * 26;
            char label[96];
            snprintf(label, sizeof label, "%s (default %s: %s)", k_padInputs[i].iniKey, k_padInputs[i].def, k_padInputs[i].label);
            Label(w, label, x + 95, y + 3, PAD_COL_W - 100);
            PadEdit(w, ID_PADMAP0 + i, x, y, 90);
        }
        int y = PAD_MAP_Y + PAD_ROWS * 26 + 10;
        Button(w, ID_PADSAVE, "&Save", 10, y, 100);
        Button(w, ID_PADRESET, "&Defaults", 120, y, 100);
        Button(w, ID_PADCLOSE, "Close", 230, y, 100);
        PadFill(w, FALSE);
        return 0;
    }
    case WM_COMMAND:
        if (LOWORD(wp) == ID_PADSAVE) {
            if (PadSave(w)) {
                SetStatus("Controller settings saved. They apply the next time the game starts.");
                DestroyWindow(w);
            }
        } else if (LOWORD(wp) == ID_PADRESET) {
            PadFill(w, TRUE); // shown only; Save writes them
        } else if (LOWORD(wp) == ID_PADCLOSE) {
            DestroyWindow(w);
        }
        return 0;
    case WM_DESTROY:
        g_padWnd = NULL;
        return 0;
    }
    return DefWindowProcA(w, msg, wp, lp);
}

static void OpenPadWindow(void)
{
    if (g_padWnd) {
        SetForegroundWindow(g_padWnd);
        return;
    }
    RECT r = {0, 0, PAD_WND_W, PAD_WND_H};
    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    AdjustWindowRect(&r, style, FALSE);
    RECT m;
    GetWindowRect(g_wnd, &m);
    g_padWnd = CreateWindowExA(WS_EX_TOPMOST, "SummonerFixPad", "SummonerFix - Controller", style, m.left + 40, m.top + 40,
                               r.right - r.left, r.bottom - r.top, g_wnd, NULL, GetModuleHandleA(NULL), NULL);
    ShowWindow(g_padWnd, SW_SHOW);
}

// The "Rebuilt exe features" window: the switches only the rebuilt exes (Sum-fixed*.exe, Sum-exp*.exe, Summoner-x64.exe)
// read; autosave only the experimental ones
// ([Experimental] Autosave..., FrameRateCap, HiResInterface, VSync, LevelReverb; [Debug] ExperimentalLog; docs/experimental-build.md). Saved with its own Save button.
typedef struct { const char *section, *iniKey, *label; int def, lo, hi; } ExpNumber;
static const ExpNumber k_expNumbers[] = {
    {"Experimental", "AutosaveMinutes", "Minutes of play between autosaves (0 = level changes only):", 5, 0, 600},
    {"Experimental", "AutosaveSlots", "Rotating autosave files (1-10):", 3, 1, 10},
    {"Experimental", "FrameRateCap", "Frame-rate cap (30-240; 0 = the game's 120):", 0, 0, 240},
};
#define EXP_NUMBER_COUNT (int)(sizeof k_expNumbers / sizeof k_expNumbers[0])
typedef struct { const char *section, *iniKey, *label; int def, id; } ExpCheck;
static const ExpCheck k_expChecks[] = {
    {"Experimental", "Autosave", "Autosave (autosave1.sav ..., never your own saves; experimental build only)", 0, ID_EXPAUTOSAVE},
    {"Experimental", "AutosaveOnLevelChange", "Also autosave after entering a new level (experimental build only)", 1, ID_EXPLEVEL},
    {"Experimental", "VSync", "VSync (OpenGL and Vulkan renderers)", 0, ID_EXPVSYNC},
    {"Experimental", "HiResInterface", "Upscaled interface images at their original size (OpenGL)", 0, ID_EXPHIRES},
    {"Experimental", "LevelReverb", "Each level's own reverb (heard only with EAX sound)", 0, ID_EXPREVERB},
    {"Debug", "ExperimentalLog", "Write experimental.log (for testing)", 0, ID_EXPLOG},
};
#define EXP_CHECK_COUNT (int)(sizeof k_expChecks / sizeof k_expChecks[0])
#define ID_EXPNUM0 460
#define EXP_WND_W 520
#define EXP_WND_H (66 + EXP_CHECK_COUNT * 24 + EXP_NUMBER_COUNT * 28 + 50)

static void ExpFill(HWND w, BOOL defaults)
{
    for (int i = 0; i < EXP_CHECK_COUNT; i++) {
        int on = defaults ? k_expChecks[i].def
                          : (int)GetPrivateProfileIntA(k_expChecks[i].section, k_expChecks[i].iniKey, k_expChecks[i].def, g_ini);
        CheckDlgButton(w, k_expChecks[i].id, on ? BST_CHECKED : BST_UNCHECKED);
    }
    for (int i = 0; i < EXP_NUMBER_COUNT; i++) {
        char v[16];
        snprintf(v, sizeof v, "%d", defaults ? k_expNumbers[i].def
                                             : (int)GetPrivateProfileIntA(k_expNumbers[i].section, k_expNumbers[i].iniKey, k_expNumbers[i].def, g_ini));
        SetDlgItemTextA(w, ID_EXPNUM0 + i, v);
    }
}

static BOOL ExpSave(HWND w)
{
    char v[16];
    for (int i = 0; i < EXP_NUMBER_COUNT; i++) {
        GetDlgItemTextA(w, ID_EXPNUM0 + i, v, sizeof v);
        int n = atoi(v);
        // the frame-rate cap is 0, or 30-240
        if (!v[0] || n < k_expNumbers[i].lo || n > k_expNumbers[i].hi || (!strcmp(k_expNumbers[i].iniKey, "FrameRateCap") && n && n < 30)) {
            MessageBoxA(w, "A number is out of range; nothing was saved.", k_expNumbers[i].label, MB_OK | MB_ICONWARNING);
            return FALSE;
        }
    }
    for (int i = 0; i < EXP_CHECK_COUNT; i++)
        WritePrivateProfileStringA(k_expChecks[i].section, k_expChecks[i].iniKey, IsDlgButtonChecked(w, k_expChecks[i].id) ? "1" : "0", g_ini);
    for (int i = 0; i < EXP_NUMBER_COUNT; i++) {
        GetDlgItemTextA(w, ID_EXPNUM0 + i, v, sizeof v);
        snprintf(v, sizeof v, "%d", atoi(v));
        WritePrivateProfileStringA(k_expNumbers[i].section, k_expNumbers[i].iniKey, v, g_ini);
    }
    return TRUE;
}

static LRESULT CALLBACK ExpWndProc(HWND w, UINT msg, WPARAM wp, LPARAM lp)
{
    switch (msg) {
    case WM_CREATE: {
        Label(w, "Read at start, only by the rebuilt exes (Sum-fixed*.exe, Sum-exp*.exe, Summoner-x64.exe).", 10, 10, EXP_WND_W - 20);
        Label(w, "The original Sum.exe with SummonerFix ignores them. Every feature is off by default.", 10, 26, EXP_WND_W - 20);
        int y = 52;
        for (int i = 0; i < EXP_CHECK_COUNT; i++, y += 24) {
            HWND cb = CreateWindowA("BUTTON", k_expChecks[i].label, WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 10, y, EXP_WND_W - 20, 20,
                                    w, (HMENU)(INT_PTR)k_expChecks[i].id, NULL, NULL);
            SendMessageA(cb, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        }
        y += 6;
        for (int i = 0; i < EXP_NUMBER_COUNT; i++, y += 28) {
            Label(w, k_expNumbers[i].label, 10, y + 3, 400);
            PadEdit(w, ID_EXPNUM0 + i, 420, y, 60);
        }
        y += 8;
        Button(w, ID_EXPSAVE, "&Save", 10, y, 100);
        Button(w, ID_EXPRESET, "&Defaults", 120, y, 100);
        Button(w, ID_EXPCLOSE, "Close", 230, y, 100);
        ExpFill(w, FALSE);
        return 0;
    }
    case WM_COMMAND:
        if (LOWORD(wp) == ID_EXPSAVE) {
            if (ExpSave(w)) {
                SetStatus("Rebuilt exe settings saved. They apply the next time a fixed or experimental exe starts.");
                DestroyWindow(w);
            }
        } else if (LOWORD(wp) == ID_EXPRESET) {
            ExpFill(w, TRUE); // shown only; Save writes them
        } else if (LOWORD(wp) == ID_EXPCLOSE) {
            DestroyWindow(w);
        }
        return 0;
    case WM_DESTROY:
        g_expWnd = NULL;
        return 0;
    }
    return DefWindowProcA(w, msg, wp, lp);
}

static void OpenExpWindow(void)
{
    if (g_expWnd) {
        SetForegroundWindow(g_expWnd);
        return;
    }
    RECT r = {0, 0, EXP_WND_W, EXP_WND_H};
    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    AdjustWindowRect(&r, style, FALSE);
    RECT m;
    GetWindowRect(g_wnd, &m);
    g_expWnd = CreateWindowExA(WS_EX_TOPMOST, "SummonerFixExp", "SummonerFix - Rebuilt exe features", style, m.left + 60, m.top + 60,
                               r.right - r.left, r.bottom - r.top, g_wnd, NULL, GetModuleHandleA(NULL), NULL);
    ShowWindow(g_expWnd, SW_SHOW);
}
// The "Cheats" window: [Cheats] (cheats.c in SummonerFix, experimental/cheats.cpp in the rebuilt exes; off by default):
// the experience multiplier (read at game start) and two keys that add gold and skill points in play (read live).
typedef struct { const char *iniKey, *label, *def; } CheatField;
static const CheatField k_cheatFields[] = {
    {"XpMultiplier", "Experience multiplier (0.1-100; 1 = off; at game start):", "1"},
    {"GoldKey", "Key that adds gold in play (key name, e.g. F7; empty = none):", ""},
    {"GoldAmount", "Gold per press (1-1000000):", "1000"},
    {"SkillPointKey", "Key that adds skill points to the selected hero (e.g. F8):", ""},
    {"SkillPointAmount", "Skill points per press (1-100):", "1"},
};
#define CHEAT_FIELD_COUNT (int)(sizeof k_cheatFields / sizeof k_cheatFields[0])
#define ID_CHEATFIELD0 480
#define CHEAT_WND_W 560
#define CHEAT_WND_H (60 + CHEAT_FIELD_COUNT * 28 + 50)
static HWND g_cheatWnd;

static void CheatFill(HWND w, BOOL defaults)
{
    for (int i = 0; i < CHEAT_FIELD_COUNT; i++) {
        char v[32];
        if (defaults)
            lstrcpynA(v, k_cheatFields[i].def, sizeof v);
        else
            GetPrivateProfileStringA("Cheats", k_cheatFields[i].iniKey, k_cheatFields[i].def, v, sizeof v, g_ini);
        SetDlgItemTextA(w, ID_CHEATFIELD0 + i, v);
    }
}

static BOOL CheatSave(HWND w)
{
    char v[CHEAT_FIELD_COUNT][32];
    for (int i = 0; i < CHEAT_FIELD_COUNT; i++)
        GetDlgItemTextA(w, ID_CHEATFIELD0 + i, v[i], sizeof v[i]);
    double m = atof(v[0]);
    int gold = atoi(v[2]), points = atoi(v[4]);
    const char *bad = NULL;
    if (m < 0.1 || m > 100.0)
        bad = k_cheatFields[0].label;
    else if (v[1][0] && _stricmp(v[1], "none") && KeyParse(v[1]) <= 0)
        bad = k_cheatFields[1].label;
    else if (gold < 1 || gold > 1000000)
        bad = k_cheatFields[2].label;
    else if (v[3][0] && _stricmp(v[3], "none") && KeyParse(v[3]) <= 0)
        bad = k_cheatFields[3].label;
    else if (points < 1 || points > 100)
        bad = k_cheatFields[4].label;
    if (bad) {
        MessageBoxA(w, "A value is out of range or not a key name; nothing was saved.", bad, MB_OK | MB_ICONWARNING);
        return FALSE;
    }
    for (int i = 0; i < CHEAT_FIELD_COUNT; i++)
        WritePrivateProfileStringA("Cheats", k_cheatFields[i].iniKey, v[i], g_ini);
    return TRUE;
}

static LRESULT CALLBACK CheatWndProc(HWND w, UINT msg, WPARAM wp, LPARAM lp)
{
    switch (msg) {
    case WM_CREATE: {
        Label(w, "For the original game with SummonerFix and every rebuilt exe. Off by default; they change how", 10, 10, CHEAT_WND_W - 20);
        Label(w, "the game plays. Keys work in play only and show a message at the top of the screen.", 10, 26, CHEAT_WND_W - 20);
        int y = 52;
        for (int i = 0; i < CHEAT_FIELD_COUNT; i++, y += 28) {
            Label(w, k_cheatFields[i].label, 10, y + 3, 420);
            PadEdit(w, ID_CHEATFIELD0 + i, 440, y, 100);
        }
        y += 8;
        Button(w, ID_EXPSAVE, "&Save", 10, y, 100);
        Button(w, ID_EXPRESET, "&Defaults", 120, y, 100);
        Button(w, ID_EXPCLOSE, "Close", 230, y, 100);
        CheatFill(w, FALSE);
        return 0;
    }
    case WM_COMMAND:
        if (LOWORD(wp) == ID_EXPSAVE) {
            if (CheatSave(w)) {
                SetStatus("Cheats saved. The keys apply at once; the experience multiplier at the next game start.");
                DestroyWindow(w);
            }
        } else if (LOWORD(wp) == ID_EXPRESET) {
            CheatFill(w, TRUE); // shown only; Save writes them
        } else if (LOWORD(wp) == ID_EXPCLOSE) {
            DestroyWindow(w);
        }
        return 0;
    case WM_DESTROY:
        g_cheatWnd = NULL;
        return 0;
    }
    return DefWindowProcA(w, msg, wp, lp);
}

static void OpenCheatWindow(void)
{
    if (g_cheatWnd) {
        SetForegroundWindow(g_cheatWnd);
        return;
    }
    RECT r = {0, 0, CHEAT_WND_W, CHEAT_WND_H};
    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    AdjustWindowRect(&r, style, FALSE);
    RECT m;
    GetWindowRect(g_wnd, &m);
    g_cheatWnd = CreateWindowExA(WS_EX_TOPMOST, "SummonerFixCheats", "SummonerFix - Cheats", style, m.left + 80, m.top + 80,
                                 r.right - r.left, r.bottom - r.top, g_wnd, NULL, GetModuleHandleA(NULL), NULL);
    ShowWindow(g_cheatWnd, SW_SHOW);
}

// The "Display" window: [Display] Renderer, Mode, GameWidth / GameHeight, WindowWidth / WindowHeight, the exclusive
// mode (ExclusiveWidth / ExclusiveHeight / ExclusiveRefresh), the three wide-screen switches, Antialiasing (OpenGL in
// SummonerFix and every build, Vulkan) and the Vulkan renderer's RenderScale / FsrSharpness, so a player never edits summonerfix.ini
// for them. The game size list: "Match my screen" (GameWidth=Auto, screensize.h) and the 768-high size for each
// common screen shape, computed as Auto computes it, named by the screens of that shape in the Steam hardware survey
// (2026); the interface is laid out for 768 lines, and the 3D world is drawn at the screen's own resolution in any
// case. The window sizes are the modes the primary display reports (EnumDisplaySettings), up to the desktop's size,
// or the survey's common sizes when it reports none.
static HWND g_dispWnd;
#define DISP_WND_W 560
#define DISP_WND_H 574
typedef struct { int sw, sh; const char *shape; } DispSize;
static const DispSize k_dispSizes[] = {
    {4, 3, "4:3, the original layout"},
    {16, 10, "16:10: 1920 x 1200, 2560 x 1600, 1280 x 800"},
    {16, 9, "16:9: 1920 x 1080, 2560 x 1440, 3840 x 2160"},
    {2560, 1080, "ultrawide 2560 x 1080"},
    {3440, 1440, "ultrawide 3440 x 1440"},
    {5120, 1440, "32:9: 5120 x 1440, 3840 x 1080"},
};
#define DISP_SIZE_COUNT (int)(sizeof k_dispSizes / sizeof k_dispSizes[0])
// The window sizes offered when the display reports no modes: the most common screens of the Steam hardware survey.
static const int k_commonWinSizes[][2] = {
    {3840, 2160}, {3440, 1440}, {2560, 1600}, {2560, 1440}, {2560, 1080}, {1920, 1200}, {1920, 1080},
    {1680, 1050}, {1600, 900}, {1440, 900}, {1366, 768}, {1280, 800}, {1280, 720},
};
static const char *const k_renderers[] = {"OpenGL", "Vulkan", "Direct3D", "Glide"};
#define RENDERER_COUNT (int)(sizeof k_renderers / sizeof k_renderers[0])
// [Display] RenderScale rows (Vulkan only): FSR 1's quality modes below 1, supersampling above.
typedef struct { const char *value, *label; } DispChoice;
static const DispChoice k_renderScales[] = {
    {"1", "1 (native)"}, {"0.77", "0.77 (FSR 1 Ultra Quality)"}, {"0.67", "0.67 (FSR 1 Quality)"},
    {"0.59", "0.59 (FSR 1 Balanced)"}, {"0.5", "0.5 (FSR 1 Performance)"}, {"1.5", "1.5 (supersampling)"},
    {"2", "2 (supersampling)"},
};
#define RENDER_SCALE_COUNT (int)(sizeof k_renderScales / sizeof k_renderScales[0])
// [Display] FsrSharpness rows, in stops: 0 the strongest, each stop half as strong.
static const DispChoice k_fsrSharpness[] = {
    {"0", "0 (strongest)"}, {"0.2", "0.2 (default)"}, {"0.5", "0.5"}, {"1", "1"}, {"2", "2 (softest)"},
};
#define FSR_SHARP_COUNT (int)(sizeof k_fsrSharpness / sizeof k_fsrSharpness[0])
// [Display] Antialiasing rows (OpenGL in SummonerFix and every build, Vulkan; 2026-11-10): multisampling.
static const DispChoice k_antialiasing[] = {
    {"0", "Off"}, {"2", "2x MSAA"}, {"4", "4x MSAA"}, {"8", "8x MSAA"},
};
#define ANTIALIAS_COUNT (int)(sizeof k_antialiasing / sizeof k_antialiasing[0])
// [Display] InterfaceScale rows (2026-11-10, docs/future/interface-scale.md): the interface's height in percent of the
// screen's, with "Match my screen" (GameWidth=Auto) and the fixed, experimental and 64-bit builds.
static const DispChoice k_uiScales[] = {
    {"100", "100% (the original size)"}, {"90", "90%"}, {"80", "80%"}, {"75", "75%"}, {"67", "67%"}, {"50", "50%"},
};
#define UI_SCALE_COUNT (int)(sizeof k_uiScales / sizeof k_uiScales[0])
// [Display] Mode rows ("Show the game:").
static const char *const k_outputModes[] = {"Fullscreen", "Window", "Exclusive"};
// The exclusive display modes (Mode=Exclusive): row 0 the desktop's (0 x 0 at 0 Hz), then the primary display's modes
// with their refresh rates, largest first, plus the ini's own when the display does not list it.
static int g_exclW[128], g_exclH[128], g_exclHz[128], g_exclCount;
static int g_dispSizeW[DISP_SIZE_COUNT + 2], g_dispSizeH[DISP_SIZE_COUNT + 2]; // per list row; 0 x 0 = Auto
static int g_dispWinW[64], g_dispWinH[64], g_dispWinCount;
static char g_dispScaleIni[16], g_dispSharpIni[16], g_dispAaIni[16], g_dispUiIni[16]; // the ini's own value when no row matches it, else ""

static HWND DispCombo(HWND parent, int id, int x, int y, int w)
{
    HWND c = CreateWindowA("COMBOBOX", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST, x, y, w, 240, parent,
                           (HMENU)(INT_PTR)id, NULL, NULL);
    SendMessageA(c, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
    return c;
}

static HWND DispCheck(HWND parent, int id, const char *text, int y)
{
    HWND cb = CreateWindowA("BUTTON", text, WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 10, y, DISP_WND_W - 20, 20, parent,
                            (HMENU)(INT_PTR)id, NULL, NULL);
    SendMessageA(cb, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
    return cb;
}

// The window sizes: the display's modes, unique, no larger than the desktop, largest first; when it reports none, the
// common sizes (no larger than the desktop if its size is known).
static void DispListWindowSizes(void)
{
    int dw, dh;
    DisplayDesktopSize(&dw, &dh);
    g_dispWinCount = 0;
    DEVMODEA dm;
    int common = 0;
    for (DWORD i = 0;; i++) {
        int w, h, seen = 0;
        if (!common) {
            ZeroMemory(&dm, sizeof dm);
            dm.dmSize = sizeof dm;
            if (!EnumDisplaySettingsA(NULL, i, &dm)) {
                if (g_dispWinCount)
                    break;
                common = 1; // no modes reported: fall back to the common sizes
                i = (DWORD)-1;
                continue;
            }
            w = (int)dm.dmPelsWidth;
            h = (int)dm.dmPelsHeight;
        } else {
            if (i >= sizeof k_commonWinSizes / sizeof k_commonWinSizes[0])
                break;
            w = k_commonWinSizes[i][0];
            h = k_commonWinSizes[i][1];
        }
        if (w < 640 || h < 480 || (dw > 0 && dh > 0 && (w > dw || h > dh)))
            continue;
        for (int k = 0; k < g_dispWinCount; k++)
            if (g_dispWinW[k] == w && g_dispWinH[k] == h)
                seen = 1;
        if (seen || g_dispWinCount >= 64)
            continue;
        int k = g_dispWinCount++;
        while (k > 0 && (g_dispWinW[k - 1] < w || (g_dispWinW[k - 1] == w && g_dispWinH[k - 1] < h))) {
            g_dispWinW[k] = g_dispWinW[k - 1];
            g_dispWinH[k] = g_dispWinH[k - 1];
            k--;
        }
        g_dispWinW[k] = w;
        g_dispWinH[k] = h;
    }
}

// The exclusive modes list: row 0 "the desktop's", then each (width, height, refresh) the primary display reports, no
// smaller than 640 x 480, largest first; then the ini's own when the display does not list it. Returns the row of
// (w, h, hz).
static int DispFillExclusive(HWND c, int w, int h, int hz)
{
    SendMessageA(c, CB_RESETCONTENT, 0, 0);
    g_exclCount = 1;
    g_exclW[0] = g_exclH[0] = g_exclHz[0] = 0;
    DEVMODEA dm;
    for (DWORD i = 0; g_exclCount < 127; i++) {
        ZeroMemory(&dm, sizeof dm);
        dm.dmSize = sizeof dm;
        if (!EnumDisplaySettingsA(NULL, i, &dm))
            break;
        int mw = (int)dm.dmPelsWidth, mh = (int)dm.dmPelsHeight, mz = (int)dm.dmDisplayFrequency, seen = 0;
        if (mw < 640 || mh < 480 || mz <= 1)
            continue;
        for (int k = 1; k < g_exclCount; k++)
            if (g_exclW[k] == mw && g_exclH[k] == mh && g_exclHz[k] == mz)
                seen = 1;
        if (seen)
            continue;
        int k = g_exclCount++;
        while (k > 1 && (g_exclW[k - 1] < mw || (g_exclW[k - 1] == mw && (g_exclH[k - 1] < mh ||
                                                                             (g_exclH[k - 1] == mh && g_exclHz[k - 1] < mz))))) {
            g_exclW[k] = g_exclW[k - 1];
            g_exclH[k] = g_exclH[k - 1];
            g_exclHz[k] = g_exclHz[k - 1];
            k--;
        }
        g_exclW[k] = mw;
        g_exclH[k] = mh;
        g_exclHz[k] = mz;
    }
    int sel = -1;
    for (int k = 0; k < g_exclCount; k++)
        if (g_exclW[k] == w && g_exclH[k] == h && g_exclHz[k] == hz)
            sel = k;
    if (sel < 0 && (w > 0 || hz > 0)) {
        g_exclW[g_exclCount] = w;
        g_exclH[g_exclCount] = h;
        g_exclHz[g_exclCount] = hz;
        sel = g_exclCount++;
    }
    char row[64];
    for (int k = 0; k < g_exclCount; k++) {
        if (!k)
            lstrcpynA(row, "The desktop's (no mode change)", sizeof row);
        else if (g_exclW[k] <= 0)
            snprintf(row, sizeof row, "The desktop's size at %d Hz", g_exclHz[k]);
        else if (g_exclHz[k] <= 0)
            snprintf(row, sizeof row, "%d x %d, the display's refresh", g_exclW[k], g_exclH[k]);
        else
            snprintf(row, sizeof row, "%d x %d at %d Hz", g_exclW[k], g_exclH[k], g_exclHz[k]);
        SendMessageA(c, CB_ADDSTRING, 0, (LPARAM)row);
    }
    return sel < 0 ? 0 : sel;
}

// A RenderScale / FsrSharpness list: its rows, plus the ini's own value as a last row when no row has it (kept in
// iniOwn, so Save writes it back unchanged). Row 0 of the table is never the default for FsrSharpness, so the default
// is looked up by value.
static void DispFillChoice(HWND c, const char *key, const DispChoice *rows, int count, char *iniOwn, BOOL defaults)
{
    char buf[16];
    SendMessageA(c, CB_RESETCONTENT, 0, 0);
    for (int i = 0; i < count; i++)
        SendMessageA(c, CB_ADDSTRING, 0, (LPARAM)rows[i].label);
    const char *def = !strcmp(key, "FsrSharpness") ? "0.2" : !strcmp(key, "Antialiasing") ? "0" : !strcmp(key, "InterfaceScale") ? "100" : "1";
    GetPrivateProfileStringA("Display", key, def, buf, sizeof buf, g_ini);
    if (defaults)
        lstrcpynA(buf, def, sizeof buf);
    int sel = -1;
    for (int i = 0; i < count; i++)
        if (atof(buf) == atof(rows[i].value))
            sel = i;
    iniOwn[0] = 0;
    if (sel < 0) {
        char row[48];
        lstrcpynA(iniOwn, buf, 16);
        snprintf(row, sizeof row, "%s (as set in summonerfix.ini)", buf);
        SendMessageA(c, CB_ADDSTRING, 0, (LPARAM)row);
        sel = count;
    }
    SendMessageA(c, CB_SETCURSEL, sel, 0);
}

static void DispSaveChoice(HWND c, const char *key, const DispChoice *rows, int count, const char *iniOwn)
{
    int i = (int)SendMessageA(c, CB_GETCURSEL, 0, 0);
    if (i >= 0 && i < count)
        WritePrivateProfileStringA("Display", key, rows[i].value, g_ini);
    else if (i == count && iniOwn[0])
        WritePrivateProfileStringA("Display", key, iniOwn, g_ini);
}

// Fills the controls from the ini (or with the defaults: OpenGL, fullscreen, Auto, 1600x1200, all three on, scale 1,
// sharpness 0.2).
static void DispFill(HWND w, BOOL defaults)
{
    char buf[32];
    int sw, sh, aw, ah;
    DisplayDesktopSize(&sw, &sh);
    DisplaySizeForAspect(sw, sh, &aw, &ah);

    HWND r = GetDlgItem(w, ID_DISPRENDER);
    GetPrivateProfileStringA("Display", "Renderer", "OpenGL", buf, sizeof buf, g_ini);
    int ri = 0;
    for (int i = 0; i < RENDERER_COUNT; i++)
        if (!defaults && !lstrcmpiA(buf, k_renderers[i]))
            ri = i;
    SendMessageA(r, CB_SETCURSEL, ri, 0);

    GetPrivateProfileStringA("Display", "Mode", "Fullscreen", buf, sizeof buf, g_ini);
    int oi = 0;
    for (int i = 0; i < 3; i++)
        if (!defaults && !lstrcmpiA(buf, k_outputModes[i]))
            oi = i;
    SendMessageA(GetDlgItem(w, ID_DISPOUTPUT), CB_SETCURSEL, oi, 0);
    int ew = defaults ? 0 : (int)GetPrivateProfileIntA("Display", "ExclusiveWidth", 0, g_ini);
    int eh = defaults ? 0 : (int)GetPrivateProfileIntA("Display", "ExclusiveHeight", 0, g_ini);
    int ez = defaults ? 0 : (int)GetPrivateProfileIntA("Display", "ExclusiveRefresh", 0, g_ini);
    if (ew <= 0 || eh <= 0)
        ew = eh = 0;
    HWND ex = GetDlgItem(w, ID_DISPEXCL);
    SendMessageA(ex, CB_SETCURSEL, DispFillExclusive(ex, ew, eh, ez < 0 ? 0 : ez), 0);
    DispFillChoice(GetDlgItem(w, ID_DISPAA), "Antialiasing", k_antialiasing, ANTIALIAS_COUNT, g_dispAaIni, defaults);
    DispFillChoice(GetDlgItem(w, ID_DISPUISCALE), "InterfaceScale", k_uiScales, UI_SCALE_COUNT, g_dispUiIni, defaults);

    // Game size: row 0 is Auto; then the fixed list; then the ini's own size if it is none of them.
    HWND s = GetDlgItem(w, ID_DISPSIZE);
    SendMessageA(s, CB_RESETCONTENT, 0, 0);
    char row[96];
    snprintf(row, sizeof row, "Match my screen: %d x %d (recommended)", aw, ah);
    SendMessageA(s, CB_ADDSTRING, 0, (LPARAM)row);
    g_dispSizeW[0] = g_dispSizeH[0] = 0;
    int rows = 1;
    for (int i = 0; i < DISP_SIZE_COUNT; i++, rows++) {
        DisplaySizeForAspect(k_dispSizes[i].sw, k_dispSizes[i].sh, &g_dispSizeW[rows], &g_dispSizeH[rows]);
        snprintf(row, sizeof row, "%d x %d (%s)", g_dispSizeW[rows], g_dispSizeH[rows], k_dispSizes[i].shape);
        SendMessageA(s, CB_ADDSTRING, 0, (LPARAM)row);
    }
    int sel = 0;
    GetPrivateProfileStringA("Display", "GameWidth", "Auto", buf, sizeof buf, g_ini);
    if (!defaults && lstrcmpiA(buf, "Auto")) {
        int gw = atoi(buf), gh = (int)GetPrivateProfileIntA("Display", "GameHeight", 768, g_ini);
        for (int i = 1; i < rows; i++)
            if (g_dispSizeW[i] == gw && g_dispSizeH[i] == gh)
                sel = i;
        if (!sel && gw > 0 && gh > 0) {
            snprintf(row, sizeof row, "%d x %d (as set in summonerfix.ini)", gw, gh);
            SendMessageA(s, CB_ADDSTRING, 0, (LPARAM)row);
            g_dispSizeW[rows] = gw;
            g_dispSizeH[rows] = gh;
            sel = rows++;
        }
    }
    SendMessageA(s, CB_SETCURSEL, sel, 0);

    // Window size: the display's modes, plus the ini's own size if the display does not list it.
    HWND ws = GetDlgItem(w, ID_DISPWIN);
    SendMessageA(ws, CB_RESETCONTENT, 0, 0);
    DispListWindowSizes();
    int ww = defaults ? 1600 : (int)GetPrivateProfileIntA("Display", "WindowWidth", 1600, g_ini);
    int wh = defaults ? 1200 : (int)GetPrivateProfileIntA("Display", "WindowHeight", 1200, g_ini);
    int found = -1;
    for (int i = 0; i < g_dispWinCount; i++)
        if (g_dispWinW[i] == ww && g_dispWinH[i] == wh)
            found = i;
    if (found < 0 && g_dispWinCount < 64) {
        g_dispWinW[g_dispWinCount] = ww;
        g_dispWinH[g_dispWinCount] = wh;
        found = g_dispWinCount++;
    }
    for (int i = 0; i < g_dispWinCount; i++) {
        snprintf(row, sizeof row, "%d x %d", g_dispWinW[i], g_dispWinH[i]);
        SendMessageA(ws, CB_ADDSTRING, 0, (LPARAM)row);
    }
    SendMessageA(ws, CB_SETCURSEL, found, 0);

    DispFillChoice(GetDlgItem(w, ID_DISPSCALE), "RenderScale", k_renderScales, RENDER_SCALE_COUNT, g_dispScaleIni, defaults);
    DispFillChoice(GetDlgItem(w, ID_DISPSHARP), "FsrSharpness", k_fsrSharpness, FSR_SHARP_COUNT, g_dispSharpIni, defaults);

    CheckDlgButton(w, ID_DISPMENUS, (defaults || GetPrivateProfileIntA("Display", "CenterMenus", 1, g_ini)) ? BST_CHECKED : BST_UNCHECKED);
    CheckDlgButton(w, ID_DISPHUD, (defaults || GetPrivateProfileIntA("Display", "CenterHud", 1, g_ini)) ? BST_CHECKED : BST_UNCHECKED);
    CheckDlgButton(w, ID_DISPPANELS,
                   (defaults || GetPrivateProfileIntA("Display", "SidePanelsOverWorld", 1, g_ini)) ? BST_CHECKED : BST_UNCHECKED);
    char fov[32] = "";
    if (!defaults)
        GetPrivateProfileStringA("Display", "FieldOfView", "", fov, sizeof fov, g_ini);
    SetDlgItemTextA(w, ID_DISPFOV, fov);
    CheckDlgButton(w, ID_DISPBADGE, (defaults || GetPrivateProfileIntA("Game", "SpeedBadge", 1, g_ini)) ? BST_CHECKED : BST_UNCHECKED);
}

// [Display] FieldOfView: empty (the game's) or 40-110 degrees. FALSE (and nothing saved) for anything else.
static BOOL DispFovValid(HWND w)
{
    char fov[32];
    GetDlgItemTextA(w, ID_DISPFOV, fov, sizeof fov);
    double v = atof(fov);
    return !fov[0] || (v >= 40 && v <= 110);
}

static void DispSave(HWND w)
{
    char buf[16];
    int ri = (int)SendMessageA(GetDlgItem(w, ID_DISPRENDER), CB_GETCURSEL, 0, 0);
    WritePrivateProfileStringA("Display", "Renderer", k_renderers[ri < 0 ? 0 : ri], g_ini);
    int oi = (int)SendMessageA(GetDlgItem(w, ID_DISPOUTPUT), CB_GETCURSEL, 0, 0);
    WritePrivateProfileStringA("Display", "Mode", k_outputModes[oi >= 0 && oi < 3 ? oi : 0], g_ini);
    int ei = (int)SendMessageA(GetDlgItem(w, ID_DISPEXCL), CB_GETCURSEL, 0, 0);
    if (ei >= 0 && ei < g_exclCount) {
        snprintf(buf, sizeof buf, "%d", g_exclW[ei]);
        WritePrivateProfileStringA("Display", "ExclusiveWidth", buf, g_ini);
        snprintf(buf, sizeof buf, "%d", g_exclH[ei]);
        WritePrivateProfileStringA("Display", "ExclusiveHeight", buf, g_ini);
        snprintf(buf, sizeof buf, "%d", g_exclHz[ei]);
        WritePrivateProfileStringA("Display", "ExclusiveRefresh", buf, g_ini);
    }
    DispSaveChoice(GetDlgItem(w, ID_DISPAA), "Antialiasing", k_antialiasing, ANTIALIAS_COUNT, g_dispAaIni);
    DispSaveChoice(GetDlgItem(w, ID_DISPUISCALE), "InterfaceScale", k_uiScales, UI_SCALE_COUNT, g_dispUiIni);
    int si = (int)SendMessageA(GetDlgItem(w, ID_DISPSIZE), CB_GETCURSEL, 0, 0);
    if (si <= 0 || !g_dispSizeW[si]) {
        WritePrivateProfileStringA("Display", "GameWidth", "Auto", g_ini);
        WritePrivateProfileStringA("Display", "GameHeight", "768", g_ini);
    } else {
        snprintf(buf, sizeof buf, "%d", g_dispSizeW[si]);
        WritePrivateProfileStringA("Display", "GameWidth", buf, g_ini);
        snprintf(buf, sizeof buf, "%d", g_dispSizeH[si]);
        WritePrivateProfileStringA("Display", "GameHeight", buf, g_ini);
    }
    int wi = (int)SendMessageA(GetDlgItem(w, ID_DISPWIN), CB_GETCURSEL, 0, 0);
    if (wi >= 0 && wi < g_dispWinCount) {
        snprintf(buf, sizeof buf, "%d", g_dispWinW[wi]);
        WritePrivateProfileStringA("Display", "WindowWidth", buf, g_ini);
        snprintf(buf, sizeof buf, "%d", g_dispWinH[wi]);
        WritePrivateProfileStringA("Display", "WindowHeight", buf, g_ini);
    }
    WritePrivateProfileStringA("Display", "CenterMenus", IsDlgButtonChecked(w, ID_DISPMENUS) ? "1" : "0", g_ini);
    WritePrivateProfileStringA("Display", "CenterHud", IsDlgButtonChecked(w, ID_DISPHUD) ? "1" : "0", g_ini);
    WritePrivateProfileStringA("Display", "SidePanelsOverWorld", IsDlgButtonChecked(w, ID_DISPPANELS) ? "1" : "0", g_ini);
    char fov[32];
    GetDlgItemTextA(w, ID_DISPFOV, fov, sizeof fov);
    WritePrivateProfileStringA("Display", "FieldOfView", fov, g_ini);
    WritePrivateProfileStringA("Game", "SpeedBadge", IsDlgButtonChecked(w, ID_DISPBADGE) ? "1" : "0", g_ini);
    DispSaveChoice(GetDlgItem(w, ID_DISPSCALE), "RenderScale", k_renderScales, RENDER_SCALE_COUNT, g_dispScaleIni);
    DispSaveChoice(GetDlgItem(w, ID_DISPSHARP), "FsrSharpness", k_fsrSharpness, FSR_SHARP_COUNT, g_dispSharpIni);
}

static LRESULT CALLBACK DispWndProc(HWND w, UINT msg, WPARAM wp, LPARAM lp)
{
    switch (msg) {
    case WM_CREATE: {
        int sw, sh;
        DisplayDesktopSize(&sw, &sh);
        char line[160];
        snprintf(line, sizeof line, "Your screen: %d x %d. Changes apply the next time the game starts (all versions).", sw, sh);
        Label(w, line, 10, 10, DISP_WND_W - 20);
        Label(w, "Renderer:", 10, 40, 130);
        HWND r = DispCombo(w, ID_DISPRENDER, 150, 37, 390);
        SendMessageA(r, CB_ADDSTRING, 0, (LPARAM) "OpenGL (recommended)");
        SendMessageA(r, CB_ADDSTRING, 0, (LPARAM) "Vulkan (64-bit builds only; the others use OpenGL)");
        SendMessageA(r, CB_ADDSTRING, 0, (LPARAM) "Direct3D (32-bit games only, needs dgVoodoo 2)");
        SendMessageA(r, CB_ADDSTRING, 0, (LPARAM) "Glide (32-bit games only, needs dgVoodoo 2)");
        Label(w, "Show the game:", 10, 72, 130);
        HWND o = DispCombo(w, ID_DISPOUTPUT, 150, 69, 280);
        SendMessageA(o, CB_ADDSTRING, 0, (LPARAM) "Fullscreen (borderless, your screen's resolution)");
        SendMessageA(o, CB_ADDSTRING, 0, (LPARAM) "In a window");
        SendMessageA(o, CB_ADDSTRING, 0, (LPARAM) "Fullscreen, exclusive (OpenGL and Vulkan)");
        Label(w, "Game resolution:", 10, 104, 130);
        DispCombo(w, ID_DISPSIZE, 150, 101, 390);
        Label(w, "The 3D world is always drawn at full resolution. This sets the", 150, 128, 400);
        Label(w, "interface's layout, made for 768 lines; a smaller interface size below uses more.", 150, 144, 400);
        Label(w, "Interface size:", 10, 172, 130);
        DispCombo(w, ID_DISPUISCALE, 150, 169, 220);
        Label(w, "(Match my screen; not Sum.exe)", 380, 172, 170);
        Label(w, "Window size:", 10, 204, 130);
        DispCombo(w, ID_DISPWIN, 150, 201, 160);
        Label(w, "(when shown in a window)", 320, 204, 200);
        Label(w, "Exclusive mode:", 10, 236, 130);
        DispCombo(w, ID_DISPEXCL, 150, 233, 220);
        Label(w, "(when fullscreen, exclusive)", 380, 236, 170);
        DispCheck(w, ID_DISPMENUS, "Centre the menus on wide screens", 266);
        DispCheck(w, ID_DISPHUD, "Centre the HUD and in-game screens on wide screens", 288);
        DispCheck(w, ID_DISPPANELS, "Keep the world full width behind the map, spells and skills panels", 310);
        Label(w, "Field of view:", 10, 340, 130);
        HWND fe = CreateWindowExA(WS_EX_CLIENTEDGE, "EDIT", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL, 150, 337, 60, 22,
                                  w, (HMENU)(INT_PTR)ID_DISPFOV, NULL, NULL);
        SendMessageA(fe, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        Label(w, "degrees, 40-110 (empty = the game's 73.74; wide screens see more)", 220, 308, 330);
        DispCheck(w, ID_DISPBADGE, "Show \"FAST x3\" while the speed key's fast mode is on", 366);
        Label(w, "OpenGL and Vulkan (not Direct3D or Glide):", 10, 398, DISP_WND_W - 20);
        Label(w, "Anti-aliasing:", 10, 422, 130);
        DispCombo(w, ID_DISPAA, 150, 419, 220);
        Label(w, "Vulkan renderer only (the 64-bit builds):", 10, 454, DISP_WND_W - 20);
        Label(w, "Render scale:", 10, 478, 130);
        DispCombo(w, ID_DISPSCALE, 150, 475, 220);
        Label(w, "FSR sharpening:", 10, 510, 130);
        DispCombo(w, ID_DISPSHARP, 150, 507, 220);
        Label(w, "(below scale 1 only)", 380, 510, 170);
        Button(w, ID_DISPSAVE, "&Save", 10, 540, 100);
        Button(w, ID_DISPRESET, "&Defaults", 120, 540, 100);
        Button(w, ID_DISPCLOSE, "Close", 230, 540, 100);
        DispFill(w, FALSE);
        return 0;
    }
    case WM_COMMAND:
        if (LOWORD(wp) == ID_DISPSAVE) {
            if (!DispFovValid(w)) {
                MessageBoxA(w, "Field of view: a number from 40 to 110, or empty for the game's own (73.74).",
                            "SummonerFix - Display", MB_OK | MB_ICONINFORMATION);
                return 0;
            }
            DispSave(w);
            SetStatus("Display settings saved. They apply the next time the game starts.");
            DestroyWindow(w);
        } else if (LOWORD(wp) == ID_DISPRESET) {
            DispFill(w, TRUE); // shown only; Save writes them
        } else if (LOWORD(wp) == ID_DISPCLOSE) {
            DestroyWindow(w);
        }
        return 0;
    case WM_DESTROY:
        g_dispWnd = NULL;
        return 0;
    }
    return DefWindowProcA(w, msg, wp, lp);
}

static void OpenDispWindow(void)
{
    if (g_dispWnd) {
        SetForegroundWindow(g_dispWnd);
        return;
    }
    RECT r = {0, 0, DISP_WND_W, DISP_WND_H};
    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
    AdjustWindowRect(&r, style, FALSE);
    RECT m;
    GetWindowRect(g_wnd, &m);
    g_dispWnd = CreateWindowExA(WS_EX_TOPMOST, "SummonerFixDisplay", "SummonerFix - Display", style, m.left + 50, m.top + 50,
                                r.right - r.left, r.bottom - r.top, g_wnd, NULL, GetModuleHandleA(NULL), NULL);
    ShowWindow(g_dispWnd, SW_SHOW);
}

static LRESULT CALLBACK WndProc(HWND w, UINT msg, WPARAM wp, LPARAM lp)
{
    switch (msg) {
    case WM_CREATE: {
        g_list = CreateWindowExA(WS_EX_CLIENTEDGE, WC_LISTVIEWA, "",
                                 WS_CHILD | WS_VISIBLE | WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS,
                                 10, 10, 520, 490, w, (HMENU)ID_LIST, NULL, NULL);
        ListView_SetExtendedListViewStyle(g_list, LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES);
        LVCOLUMNA col;
        ZeroMemory(&col, sizeof col);
        col.mask = LVCF_TEXT | LVCF_WIDTH;
        col.pszText = "Action"; col.cx = 270; ListView_InsertColumn(g_list, 0, &col);
        col.pszText = "Game key"; col.cx = 110; ListView_InsertColumn(g_list, 1, &col);
        col.pszText = "Also on"; col.cx = 130; ListView_InsertColumn(g_list, 2, &col);
        for (int i = 0; i < ACTION_COUNT; i++) {
            LVITEMA it;
            ZeroMemory(&it, sizeof it);
            it.mask = LVIF_TEXT;
            it.iItem = i;
            it.pszText = (char *)k_actions[i].action;
            ListView_InsertItem(g_list, &it);
        }
        for (int h = 0; h < HOTKEY_COUNT; h++) {
            LVITEMA it;
            ZeroMemory(&it, sizeof it);
            it.mask = LVIF_TEXT;
            it.iItem = ACTION_COUNT + h;
            it.pszText = (char *)k_hotkeys[h].action;
            ListView_InsertItem(g_list, &it);
        }
        Button(w, ID_CHANGE, "&Change key...", 540, 10, 120);
        Button(w, ID_CLEAR, "C&lear", 540, 45, 120);
        Button(w, ID_RESET, "&Reset all", 540, 80, 120);
        Label(w, "Game options:", 540, 125, 200);
        HWND cb = CreateWindowA("BUTTON", "Skip intro movies", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 540, 143, 200, 20,
                                w, (HMENU)(INT_PTR)ID_SKIPMOVIES, NULL, NULL);
        SendMessageA(cb, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        cb = CreateWindowA("BUTTON", "Speed key toggles (off = hold)", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 540, 163, 200, 20,
                           w, (HMENU)(INT_PTR)ID_SPEEDTOGGLE, NULL, NULL);
        SendMessageA(cb, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        for (int i = 0; i < NUM_OPTION_COUNT; i++) {
            int y = 190 + i * 42;
            Label(w, k_numOptions[i].label, 540, y, 200);
            HWND e = CreateWindowExA(WS_EX_CLIENTEDGE, "EDIT", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL, 540, y + 16, 60, 22,
                                     w, (HMENU)(INT_PTR)k_numOptions[i].id, NULL, NULL);
            SendMessageA(e, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
            Label(w, k_numOptions[i].hint, 606, y + 19, 140);
        }
        Label(w, "Bug fixes (next game start):", 770, 125, 230);
        cb = CreateWindowA("BUTTON", "Fix bugs in the original game", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 770, 143, 230, 20,
                           w, (HMENU)(INT_PTR)ID_FIXALL, NULL, NULL);
        SendMessageA(cb, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        Button(w, ID_FIXLIST, "C&hoose fixes...", 770, 168, 120);
        Label(w, "Off = as the original game. Saved with", 770, 202, 230);
        Label(w, "Save options.", 770, 218, 230);
        Label(w, "Experimental (next game start):", 770, 250, 230);
        cb = CreateWindowA("BUTTON", "Tentacle Beast grabs and throws", WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX, 770, 268, 230, 20,
                           w, (HMENU)(INT_PTR)ID_TENTACLE, NULL, NULL);
        SendMessageA(cb, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        Label(w, "Grab chance (%):", 770, 296, 100);
        HWND te = CreateWindowExA(WS_EX_CLIENTEDGE, "EDIT", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL | ES_NUMBER, 870, 293, 40, 22,
                                  w, (HMENU)(INT_PTR)ID_TENTCHANCE, NULL, NULL);
        SendMessageA(te, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        Label(w, "Off = as the original game (the", 770, 322, 230);
        Label(w, "developers switched it off).", 770, 338, 230);
        Button(w, ID_APPLY, "Save &options", 540, 320, 120);
        Label(w, "Console command for a key:", 540, 372, 200);
        HWND ce = CreateWindowExA(WS_EX_CLIENTEDGE, "EDIT", "", WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL, 540, 390, 200, 22,
                                  w, (HMENU)(INT_PTR)ID_CONSOLE_CMD, NULL, NULL);
        SendMessageA(ce, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        Button(w, ID_CONSOLE_BIND, "&Bind key...", 540, 418, 120);
        Label(w, "Controller (next game start):", 770, 372, 230);
        Button(w, ID_PADOPEN, "Co&ntroller...", 770, 390, 120);
        Button(w, ID_CHEATOPEN, "Chea&ts...", 900, 390, 100);
        Label(w, "Rebuilt exes (Sum-fixed, Sum-exp):", 770, 424, 230);
        Button(w, ID_EXPOPEN, "Fe&atures...", 770, 442, 120);
        Button(w, ID_CLOSE, "Close", 540, 472, 120);
        Button(w, ID_DISPOPEN, "&Display / resolution...", 770, 472, 170);
        g_status = CreateWindowA("STATIC", "", WS_CHILD | WS_VISIBLE, 10, 510, 990, 20, w, (HMENU)ID_STATUS, NULL, NULL);
        SendMessageA(g_status, WM_SETFONT, (WPARAM)GetStockObject(DEFAULT_GUI_FONT), TRUE);
        Load();
        LoadConsoleKeys();
        Refresh();
        g_wnd = w;
        LoadOptions();
        ListView_SetItemState(g_list, 0, LVIS_SELECTED | LVIS_FOCUSED, LVIS_SELECTED | LVIS_FOCUSED);
        SetStatus(GetFileAttributesA(g_ini) == INVALID_FILE_ATTRIBUTES
                      ? "summonerfix.ini not found next to this program; it will be created."
                      : "Select an action and click Change key. Changes apply to a running game at once (F10 in game opens this window).");
        return 0;
    }
    case WM_NOTIFY:
        if (((NMHDR *)lp)->idFrom == ID_LIST && ((NMHDR *)lp)->code == NM_DBLCLK)
            StartCapture();
        return 0;
    case WM_COMMAND:
        switch (LOWORD(wp)) {
        case ID_CHANGE: StartCapture(); break;
        case ID_CLEAR: ClearRow(); break;
        case ID_RESET: ResetAll(); break;
        case ID_APPLY: ApplyOptions(); break;
        case ID_FIXLIST: OpenFixWindow(); break;
        case ID_PADOPEN: OpenPadWindow(); break;
        case ID_EXPOPEN: OpenExpWindow(); break;
        case ID_CHEATOPEN: OpenCheatWindow(); break;
        case ID_DISPOPEN: OpenDispWindow(); break;
        case ID_CONSOLE_BIND: StartConsoleBind(); break;
        case ID_CLOSE: DestroyWindow(w); break;
        }
        return 0;
    case WM_DESTROY:
        StopCapture();
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcA(w, msg, wp, lp);
}

// Windows 11 Smart App Control: when it enforces (VerifiedAndReputablePolicyState = 1), Windows refuses to load the
// unsigned dinput.dll and the game starts silently without SummonerFix. Say so once at start-up (docs/summonerfix).
static void WarnSmartAppControl(void)
{
    HKEY k;
    DWORD state = 0, size = sizeof state, type = 0;
    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Control\\CI\\Policy", 0, KEY_QUERY_VALUE, &k) != ERROR_SUCCESS)
        return;
    LONG rc = RegQueryValueExA(k, "VerifiedAndReputablePolicyState", NULL, &type, (BYTE *)&state, &size);
    RegCloseKey(k);
    if (rc != ERROR_SUCCESS || type != REG_DWORD || state != 1)
        return;
    MessageBoxA(NULL,
                "Smart App Control is on.\n\n"
                "Windows will not load SummonerFix (dinput.dll is not signed by a trusted publisher). The game still "
                "starts, but without SummonerFix: original speed, no OpenGL or widescreen fixes, no bug fixes, and "
                "these settings have no effect.\n\n"
                "Your choices: turn Smart App Control off (Windows Security, App & browser control; Windows cannot "
                "turn it back on without a reset), or play without SummonerFix.",
                "SummonerFix - Smart App Control", MB_OK | MB_ICONWARNING);
}

int WINAPI WinMain(HINSTANCE inst, HINSTANCE prev, LPSTR cmd, int show)
{
    (void)prev; (void)cmd;
    WarnSmartAppControl();
    GetModuleFileNameA(NULL, g_ini, MAX_PATH);
    char *slash = strrchr(g_ini, '\\');
    strcpy(slash ? slash + 1 : g_ini, "summonerfix.ini");

    INITCOMMONCONTROLSEX icc = {sizeof icc, ICC_LISTVIEW_CLASSES};
    InitCommonControlsEx(&icc);
    WNDCLASSA wc = {0};
    wc.lpfnWndProc = WndProc;
    wc.hInstance = inst;
    wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    wc.hbrBackground = (HBRUSH)(COLOR_BTNFACE + 1);
    wc.lpszClassName = "SummonerFixConfig";
    wc.hIcon = LoadIcon(NULL, IDI_APPLICATION);
    RegisterClassA(&wc);
    wc.lpfnWndProc = FixWndProc;
    wc.lpszClassName = "SummonerFixFixes";
    RegisterClassA(&wc);
    wc.lpfnWndProc = PadWndProc;
    wc.lpszClassName = "SummonerFixPad";
    RegisterClassA(&wc);
    wc.lpfnWndProc = ExpWndProc;
    wc.lpszClassName = "SummonerFixExp";
    RegisterClassA(&wc);
    wc.lpfnWndProc = DispWndProc;
    wc.lpszClassName = "SummonerFixDisplay";
    RegisterClassA(&wc);
    wc.lpfnWndProc = CheatWndProc;
    wc.lpszClassName = "SummonerFixCheats";
    RegisterClassA(&wc);
    wc.lpszClassName = "SummonerFixConfig"; // the main window below is created by this name
    RECT r = {0, 0, 1010, 540};
    DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    AdjustWindowRect(&r, style, FALSE);
    g_wnd = CreateWindowExA(WS_EX_TOPMOST, wc.lpszClassName, "SummonerFix - Key bindings and options", style, CW_USEDEFAULT, CW_USEDEFAULT,
                          r.right - r.left, r.bottom - r.top, NULL, NULL, inst, NULL);
    ShowWindow(g_wnd, show);
    MSG m;
    while (GetMessageA(&m, NULL, 0, 0) > 0) {
        if (!IsDialogMessageA(g_wnd, &m) && !(g_fixWnd && IsDialogMessageA(g_fixWnd, &m)) &&
            !(g_padWnd && IsDialogMessageA(g_padWnd, &m)) && !(g_expWnd && IsDialogMessageA(g_expWnd, &m))) {
            TranslateMessage(&m);
            DispatchMessageA(&m);
        }
    }
    return 0;
}
