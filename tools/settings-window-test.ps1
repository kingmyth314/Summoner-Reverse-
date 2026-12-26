# The settings window of the Rust game against SummonerFixConfig (round 17): the same clicks in both must write the same summonerfix.ini.
#   .\tools\settings-window-test.ps1 -Rust build\rust\Summoner-x64.exe [-C build\SummonerFixConfig.exe] [-Out DIR] [-Shots]
# Drives both programs through window messages (never the mouse or the keyboard), each in a folder of its own with the same ini, and compares the two
# files byte for byte after every step. Then the Rust window alone: no ini, untouched settings, bad values, the lists' own rows, and whether every text
# fits its control at 100, 125, 150 and 200 % (-Shots saves a picture of each window). Needs no game files. Exit 1 on a difference.
# Windows does not pass posted keys to the thread hooks config.c waits for a key with, so the key steps use a second C program made here: config.c itself,
# with a GetMessage that hands posted keys and mouse buttons to those two hook functions (needs i686-w64-mingw32-gcc on PATH or in CLANG_DIR).
# The five parts run side by side, about 40 s in all; -Part runs one of them.
param([Parameter(Mandatory)][string]$Rust, [string]$C, [string]$Out, [switch]$Shots, [ValidateSet('options', 'display', 'keys', 'alone', 'fit')][string]$Part)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
if (-not $C) { $C = Join-Path $repo 'build\SummonerFixConfig.exe' }
if (-not $Out) { $Out = Join-Path $repo 'build\settings-test' }
if (-not $Part) {
  $t0 = Get-Date; $bad = 0
  $runs = foreach ($n in 'options', 'display', 'keys', 'alone', 'fit') {
    $line = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" -Rust `"$Rust`" -C `"$C`" -Out `"$Out\$n`" -Part $n" + $(if ($Shots) { ' -Shots' })
    $i = New-Object Diagnostics.ProcessStartInfo 'powershell', $line; $i.UseShellExecute = $false; $i.RedirectStandardOutput = $true; $i.WorkingDirectory = (Get-Location).Path
    $q = [Diagnostics.Process]::Start($i); [pscustomobject]@{ Name = $n; P = $q; Text = $q.StandardOutput.ReadToEndAsync() }
  }
  foreach ($r in $runs) { $r.P.WaitForExit(); Write-Output "$($r.Name): $($r.Text.Result.Trim())"; if ($r.P.ExitCode) { $bad++ } }
  Write-Output "$bad of 5 parts failed, $([int]((Get-Date) - $t0).TotalSeconds) s"; exit [int]($bad -gt 0)
}
foreach ($d in $Out, "$Out\c", "$Out\r") { New-Item -ItemType Directory -Force $d | Out-Null }
$Out = (Resolve-Path $Out).Path

Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Collections.Generic; using System.Diagnostics; using System.Drawing; using System.Runtime.InteropServices; using System.Text; using System.Threading;
public class App {
  delegate bool EnumProc(IntPtr w, IntPtr l);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct SIZE { public int W, H; }
  [DllImport("user32")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32")] static extern bool EnumChildWindows(IntPtr p, EnumProc f, IntPtr l);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr w, out int pid);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr w);
  [DllImport("user32")] static extern bool IsWindow(IntPtr w);
  [DllImport("user32")] static extern bool IsWindowEnabled(IntPtr w);
  [DllImport("user32")] static extern IntPtr GetDlgItem(IntPtr w, int id);
  [DllImport("user32")] static extern int GetDlgCtrlID(IntPtr w);
  [DllImport("user32")] static extern bool GetClientRect(IntPtr w, out RECT r);
  [DllImport("user32")] static extern bool GetWindowRect(IntPtr w, out RECT r);
  [DllImport("user32", CharSet=CharSet.Ansi)] static extern int GetClassName(IntPtr w, StringBuilder s, int n);
  [DllImport("user32", CharSet=CharSet.Ansi)] static extern IntPtr SendMessage(IntPtr w, int m, IntPtr a, IntPtr b);
  [DllImport("user32", CharSet=CharSet.Ansi, EntryPoint="SendMessageA")] static extern IntPtr SendText(IntPtr w, int m, IntPtr a, string b);
  [DllImport("user32", CharSet=CharSet.Ansi, EntryPoint="SendMessageA")] static extern IntPtr ReadText(IntPtr w, int m, IntPtr a, StringBuilder b);
  [DllImport("user32")] static extern bool PostMessage(IntPtr w, int m, IntPtr a, IntPtr b);
  [DllImport("user32")] static extern bool PrintWindow(IntPtr w, IntPtr dc, int f);
  [DllImport("user32")] static extern bool SetProcessDpiAwarenessContext(IntPtr c);
  [DllImport("kernel32")] static extern IntPtr VirtualAllocEx(IntPtr p, IntPtr a, IntPtr n, int t, int prot);
  [DllImport("kernel32")] static extern bool WriteProcessMemory(IntPtr p, IntPtr a, byte[] b, IntPtr n, IntPtr w);
  [DllImport("kernel32")] static extern bool ReadProcessMemory(IntPtr p, IntPtr a, byte[] b, IntPtr n, IntPtr r);
  [DllImport("gdi32")] static extern IntPtr GetStockObject(int i);
  [DllImport("gdi32")] static extern int GetObjectA(IntPtr o, int n, byte[] b);
  [DllImport("gdi32")] static extern IntPtr CreateFontIndirectA(byte[] b);
  [DllImport("gdi32")] static extern IntPtr CreateCompatibleDC(IntPtr d);
  [DllImport("gdi32")] static extern IntPtr SelectObject(IntPtr d, IntPtr o);
  [DllImport("gdi32", CharSet=CharSet.Ansi)] static extern bool GetTextExtentPoint32A(IntPtr d, string s, int n, out SIZE z);

  public static void Aware() { SetProcessDpiAwarenessContext((IntPtr)(-2)); }
  public Process P; public IntPtr Main; bool wide; IntPtr remote;
  public static string Class(IntPtr w) { var s = new StringBuilder(64); GetClassName(w, s, 64); return s.ToString(); }
  public static string Text(IntPtr w) { var s = new StringBuilder(512); ReadText(w, 0x0D, (IntPtr)512, s); return s.ToString(); }

  public App(string exe, string args, bool is64) {
    var i = new ProcessStartInfo(exe, args); i.UseShellExecute = false; i.WorkingDirectory = System.IO.Path.GetDirectoryName(exe);
    P = Process.Start(i); wide = is64;
    Main = Until(delegate { foreach (var w in Windows()) if (Class(w) == "SummonerFixConfig" || Class(w) == "SummonerSettings") return w; return IntPtr.Zero; }, "main window");
    remote = VirtualAllocEx(P.Handle, IntPtr.Zero, (IntPtr)4096, 0x3000, 4);
  }
  IntPtr Until(Func<IntPtr> f, string what) {
    var t = Stopwatch.StartNew();
    while (t.ElapsedMilliseconds < 8000) { if (P.HasExited) throw new Exception("the program ended while waiting for " + what); var r = f(); if (r != IntPtr.Zero) return r; Thread.Sleep(5); }
    throw new Exception("no " + what + " after 8 s");
  }
  public List<IntPtr> Windows() {
    var l = new List<IntPtr>(); EnumWindows(delegate(IntPtr w, IntPtr x) { int p; GetWindowThreadProcessId(w, out p); if (p == P.Id && IsWindowVisible(w)) l.Add(w); return true; }, IntPtr.Zero); return l;
  }
  public static List<IntPtr> Children(IntPtr w) { var l = new List<IntPtr>(); EnumChildWindows(w, delegate(IntPtr c, IntPtr x) { l.Add(c); return true; }, IntPtr.Zero); return l; }
  public IntPtr Box() { foreach (var w in Windows()) if (Class(w) == "#32770") return w; return IntPtr.Zero; }
  public IntPtr Item(IntPtr w, int id) { var c = GetDlgItem(w, id); if (c == IntPtr.Zero) throw new Exception("no control " + id + " in " + Text(w)); return c; }
  public void Sync(IntPtr w) { SendMessage(w, 0, IntPtr.Zero, IntPtr.Zero); }
  // a click that opens no box: done when it returns
  public void Click(IntPtr w, int id) { SendMessage(Item(w, id), 0xF5, IntPtr.Zero, IntPtr.Zero); }
  public void Post(IntPtr w, int id) { PostMessage(Item(w, id), 0xF5, IntPtr.Zero, IntPtr.Zero); }
  public IntPtr Open(int id) { Post(Main, id); return Opened(id); }
  public IntPtr Opened(int id) {
    var r = Until(delegate { foreach (var w in Windows()) if (w != Main && Class(w) != "#32770") return w; return IntPtr.Zero; }, "window of button " + id); Sync(r); return r;
  }
  // Save or Close: true when the window closed, false when a message box came (its text in LastBox), which is answered with OK
  public string LastBox = "";
  public bool Finish(IntPtr w, int id) { Post(w, id); return Finished(w, id); }
  public bool Finished(IntPtr w, int id) {
    var r = Until(delegate { var b = Box(); return b != IntPtr.Zero ? b : IsWindow(w) ? IntPtr.Zero : Main; }, "end of " + id);
    if (r == Main) { Sync(Main); return true; }
    Answer(r, 2); return false;
  }
  public void Answer(IntPtr box, int id) {
    LastBox = ""; foreach (var c in Children(box)) if (Class(c) == "Static" && Text(c) != "") LastBox = Text(c);
    PostMessage(GetDlgItem(box, id), 0xF5, IntPtr.Zero, IntPtr.Zero);
    Until(delegate { return IsWindow(box) ? IntPtr.Zero : Main; }, "end of the box"); Sync(Main);
  }
  // a button of a page that asks: the question answered, its text returned; and the next box, with OK
  public string Ask(IntPtr w, int id, int answer) { Post(w, id); Answer(Until(Box, "question of button " + id), answer); Sync(w); return LastBox; }
  public string Said(IntPtr w) { Answer(Until(Box, "result"), 2); Sync(w); return LastBox; }
  public bool Enabled(IntPtr w, int id) { return IsWindowEnabled(Item(w, id)); }
  public void ClickAnswer(int id, int answer) { Post(Main, id); Answer(Until(Box, "question of button " + id), answer); }
  public void SetText(IntPtr w, int id, string s) { SendText(Item(w, id), 0x0C, IntPtr.Zero, s); }
  public string GetText(IntPtr w, int id) { return Text(Item(w, id)); }
  public bool Checked(IntPtr w, int id) { return SendMessage(Item(w, id), 0xF0, IntPtr.Zero, IntPtr.Zero) == (IntPtr)1; }
  public int ByText(IntPtr w, string s) { foreach (var c in Children(w)) if (Text(c) == s) return GetDlgCtrlID(c); throw new Exception("no control \"" + s + "\""); }
  public int Rows(IntPtr w, int id) { return (int)SendMessage(Item(w, id), 0x146, IntPtr.Zero, IntPtr.Zero); }
  public int Row(IntPtr w, int id) { return (int)SendMessage(Item(w, id), 0x147, IntPtr.Zero, IntPtr.Zero); }
  public void SetRow(IntPtr w, int id, int row) { SendMessage(Item(w, id), 0x14E, (IntPtr)row, IntPtr.Zero); }
  public static string RowText(IntPtr c, int row) { var s = new StringBuilder(512); ReadText(c, 0x148, (IntPtr)row, s); return s.ToString(); }
  public string RowText(IntPtr w, int id, int row) { return RowText(Item(w, id), row); }

  // the key list
  public int ListRows() { return (int)SendMessage(Item(Main, 100), 0x1004, IntPtr.Zero, IntPtr.Zero); }
  public void ListSelect(int row) {
    var l = Item(Main, 100); var b = new byte[64]; b[12] = b[16] = 3; // LVITEM state and stateMask: selected, focused
    WriteProcessMemory(P.Handle, remote, b, (IntPtr)64, IntPtr.Zero); SendMessage(l, 0x102B, (IntPtr)row, remote);
    if ((int)SendMessage(l, 0x100C, (IntPtr)(-1), (IntPtr)2) != row) throw new Exception("row " + row + " not selected");
  }
  public string ListText(int row, int col) {
    var b = new byte[4096]; long text = remote.ToInt64() + 256;
    BitConverter.GetBytes(col).CopyTo(b, 8);
    if (wide) { BitConverter.GetBytes(text).CopyTo(b, 24); BitConverter.GetBytes(512).CopyTo(b, 32); }
    else { BitConverter.GetBytes((int)text).CopyTo(b, 20); BitConverter.GetBytes(512).CopyTo(b, 24); }
    WriteProcessMemory(P.Handle, remote, b, (IntPtr)1024, IntPtr.Zero);
    SendMessage(Item(Main, 100), 0x102D, (IntPtr)row, remote);
    ReadProcessMemory(P.Handle, remote, b, (IntPtr)1024, IntPtr.Zero);
    int n = 0; while (b[256 + n] != 0) n++; return Encoding.Default.GetString(b, 256, n);
  }
  // the next key (scan code, 0x80 = extended) or mouse button (0x100 + 0..4) after Change key or Bind key
  public void Key(int code) {
    var l = Item(Main, 100);
    if (code < 0x100) PostMessage(l, 0x100, (IntPtr)0, (IntPtr)(1 | (code & 0x7f) << 16 | ((code & 0x80) != 0 ? 1 << 24 : 0)));
    else { int k = code - 0x100; PostMessage(l, new int[] { 0x201, 0x204, 0x207, 0x20B, 0x20B }[k], (IntPtr)(k < 3 ? 0 : (k - 2) << 16), IntPtr.Zero); }
    Until(delegate { return GetText(Main, 101) == "&Change key..." ? Main : IntPtr.Zero; }, "end of the wait for a key"); Sync(Main);
  }
  public void End() { if (!P.HasExited) { PostMessage(Main, 0x10, IntPtr.Zero, IntPtr.Zero); if (!P.WaitForExit(5000)) { P.Kill(); throw new Exception("the program did not end"); } } }

  // texts that do not fit their control
  static IntPtr dc = CreateCompatibleDC(IntPtr.Zero);
  static int Width(string s) { SIZE z; s = s.Replace("&&", "\u0001").Replace("&", "").Replace("\u0001", "&"); GetTextExtentPoint32A(dc, s, s.Length, out z); return z.W; }
  public static List<string> Unfit(IntPtr w, int dpi) {
    var f = new byte[60]; GetObjectA(GetStockObject(17), 60, f); BitConverter.GetBytes(BitConverter.ToInt32(f, 0) * dpi / 96).CopyTo(f, 0); SelectObject(dc, CreateFontIndirectA(f));
    var l = new List<string>(); RECT p; GetClientRect(w, out p);
    foreach (var c in Children(w)) {
      RECT r; GetClientRect(c, out r); string k = Class(c), t = Text(c); int id = GetDlgCtrlID(c);
      if (k == "Static" && id != 105 && Width(t) > r.R) l.Add(string.Format("\"{0}\" {1} > {2}", t, Width(t), r.R));
      if (k == "Button" && Width(t) + 18 * dpi / 96 > r.R) l.Add(string.Format("\"{0}\" {1} + 18 > {2}", t, Width(t), r.R));
      if (k == "ComboBox") for (int i = 0, n = (int)SendMessage(c, 0x146, IntPtr.Zero, IntPtr.Zero); i < n; i++) { string s = RowText(c, i); if (Width(s) + 24 * dpi / 96 > r.R) l.Add(string.Format("row \"{0}\" {1} + 24 > {2}", s, Width(s), r.R)); }
    }
    return l;
  }
  public static void Shot(IntPtr w, string file) {
    RECT r; GetWindowRect(w, out r);
    using (var b = new Bitmap(r.R - r.L, r.B - r.T)) { using (var g = Graphics.FromImage(b)) { var d = g.GetHdc(); PrintWindow(w, d, 2); g.ReleaseHdc(d); } b.Save(file); }
  }
}
'@
[App]::Aware()

$script:steps = 0; $script:bad = 0
$cIni = "$Out\c\summonerfix.ini"; $rIni = "$Out\r\summonerfix.ini"
function Read-Ini($p) { if (Test-Path $p) { [IO.File]::ReadAllText($p, [Text.Encoding]::Default) } else { '' } }
function Write-Ini($text) { foreach ($p in $cIni, $rIni) { [IO.File]::WriteAllText($p, $text, [Text.Encoding]::Default) } }
function Fail($m) { $script:bad++; Write-Output "  DIFFERENT $m" }
function Expect($what, $got, $want) { $script:steps++; if ("$got" -cne "$want") { Fail "${what}: got '$got', expected '$want'" } }
# both files after a step: equal, and changed from before (or unchanged with -Same)
$script:last = ''
function Compare-Ini($what, [switch]$Same) {
  $script:steps++
  $a = Read-Ini $cIni; $b = Read-Ini $rIni
  if ($a -cne $b) { Fail $what; $x = $a -split "`r`n"; $y = $b -split "`r`n"; Compare-Object $x $y -CaseSensitive | Select-Object -First 6 | ForEach-Object { Write-Output "      $($_.SideIndicator) $($_.InputObject)" }; Write-Ini $a }
  elseif (($a -ceq $script:last) -ne [bool]$Same) { Fail "$what (the files $(if ($Same) {'changed'} else {'did not change'}))" }
  $script:last = $a
}
# the same action in both programs' page: { param($app, $window) ... }
function Step-Page($what, $open, $save, [scriptblock]$do, [switch]$Same, [switch]$Refused) {
  $two = $script:cApp, $script:rApp # both at once: half the time
  foreach ($app in $two) { $app.Post($app.Main, $open) }
  $ws = foreach ($app in $two) { $app.Opened($open) }
  foreach ($n12 in 0, 1) { & $do $two[$n12] $ws[$n12]; $two[$n12].Post($ws[$n12], $save) } # not $i: the step's own code uses that name
  $boxes = foreach ($n12 in 0, 1) { if ($two[$n12].Finished($ws[$n12], $save)) { 'saved' } else { 'refused'; [void]$two[$n12].Finish($ws[$n12], $script:closeId[$open]) } }
  Compare-Ini $what -Same:($Same -or $Refused)
  Expect "$what, saved or refused" ($boxes -join ' ') $(if ($Refused) { 'refused refused' } else { 'saved saved' })
}
function Step-Main($what, [scriptblock]$do, [switch]$Same) { foreach ($app in $script:cApp, $script:rApp) { & $do $app $app.Main }; Compare-Ini $what -Same:$Same }
$script:closeId = @{ 115 = 117; 120 = 124; 125 = 134; 148 = 134; 135 = 147 }
function Stop-All { foreach ($a in $script:cApp, $script:rApp) { if ($a) { $a.End() } }; $script:cApp = $script:rApp = $null }

$cExe = "$Out\c\SummonerFixConfig.exe"; $kExe = "$Out\c\config-keys.exe"; $rExe = "$Out\r\SummonerSettingsTest.exe"
Copy-Item $C $cExe -Force; Copy-Item $Rust $rExe -Force
$wrapper = @'
#include <windows.h>
static BOOL WINAPI TestGetMessage(LPMSG m, HWND w, UINT lo, UINT hi);
#define GetMessageA TestGetMessage
#include "config.c"
#undef GetMessageA
static BOOL WINAPI TestGetMessage(LPMSG m, HWND w, UINT lo, UINT hi)
{
    BOOL r;
    while ((r = GetMessageA(m, w, lo, hi)) > 0 && g_capturing >= 0) {
        if (m->message == WM_KEYDOWN) { KeyHook(HC_ACTION, m->wParam, m->lParam); continue; }
        if (g_mouseHook && (m->message == WM_LBUTTONDOWN || m->message == WM_RBUTTONDOWN || m->message == WM_MBUTTONDOWN || m->message == WM_XBUTTONDOWN)) {
            MOUSEHOOKSTRUCTEX s; ZeroMemory(&s, sizeof s);
            ((MOUSEHOOKSTRUCT *)&s)->hwnd = m->hwnd; s.mouseData = (DWORD)m->wParam;
            MouseHook(HC_ACTION, m->message, (LPARAM)&s); continue;
        }
        break;
    }
    return r;
}
'@
[IO.File]::WriteAllText("$Out\c\config-keys.c", $wrapper)
$cc = (Get-Command i686-w64-mingw32-gcc -ErrorAction SilentlyContinue).Source
if (-not $cc) { $cc = Join-Path $env:CLANG_DIR 'i686-w64-mingw32-gcc.exe' }
& $cc -O2 -w -static -mwindows -o $kExe "$Out\c\config-keys.c" "-I$repo\src\summonerfix-config" -lcomctl32 -luser32 -lgdi32 -ladvapi32
if ($LASTEXITCODE) { throw 'config-keys.c did not compile' }

$t0 = Get-Date
try {
  # The start of the first three parts: the repository's ini after the C program saved each window once, so that every key is there.
  function Start-Both($program) {
    Write-Ini (Read-Ini "$repo\src\summonerfix\summonerfix.ini")
    $script:cApp = New-Object App $cExe, '', $false
    foreach ($p in @(115, 116), @(120, 122), @(125, 132), @(148, 132), @(135, 145)) { $w = $cApp.Open($p[0]); [void]$cApp.Finish($w, $p[1]) }
    $cApp.Click($cApp.Main, 110); $cApp.End()
    $script:last = Read-Ini $cIni; Write-Ini $last
    $script:cApp = New-Object App $program, '', $false; $script:rApp = New-Object App $rExe, '-settings', $true
  }

  # ---- every control both have
  if ($Part -eq 'options') {
  Start-Both $cExe
  foreach ($id in 106, 111, 118) { foreach ($n in 1, 2) { Step-Main "main check $id, click $n" { param($a, $w) $a.Click($w, $id); $a.Click($w, 110) } } }
  foreach ($id in 107, 108, 109) { foreach ($v in '3', '7.5', '') { Step-Main "main edit $id = '$v'" { param($a, $w) $a.SetText($w, $id, $v); $a.Click($w, 110) } } }
  Step-Main 'grab chance 25' { param($a, $w) $a.SetText($w, 119, '25'); $a.Click($w, 110) }
  foreach ($v in @(107, '-1', ''), @(109, 'x', ''), @(119, '101', '25'), @(119, '', '25')) {
    Step-Main "main edit $($v[0]) = '$($v[1])' refused" { param($a, $w) $a.SetText($w, $v[0], $v[1]); $a.Click($w, 110); $a.SetText($w, $v[0], $v[2]) } -Same
  }
  foreach ($t in 'Tall bosses: bar and clicks at full height', 'Click radius not squared (closer clicks)', 'Damage dice 1 to die (off: as shipped)', 'Shadow sizes from shadows.tbl (trial)') {
    Step-Page "fix '$t'" 115 116 { param($a, $w) $a.Click($w, $a.ByText($w, $t)) }
  }
  Step-Page 'controller on' 120 122 { param($a, $w) $a.Click($w, 121) }
  foreach ($v in @(400, '1000'), @(401, '600'), @(402, '20000'), @(403, '99')) { Step-Page "controller number $($v[0])" 120 122 { param($a, $w) $a.SetText($w, $v[0], $v[1]) } }
  foreach ($i in 0..19) { $v = ('none', 'F9', 'MouseMiddle', '0x5B', '')[$i % 5]; Step-Page "controller input $i = '$v'" 120 122 { param($a, $w) $a.SetText($w, 420 + $i, $v) } }
  foreach ($v in @(400, '30001'), @(401, ''), @(403, '0'), @(420, 'Mouse4'), @(439, 'nokey')) { Step-Page "controller $($v[0]) = '$($v[1])'" 120 122 { param($a, $w) $a.SetText($w, $v[0], $v[1]) } -Refused }
  Step-Page 'controller defaults' 120 122 { param($a, $w) $a.Click($w, 123) }
  foreach ($id in 126..130) { Step-Page "feature check $id" 125 132 { param($a, $w) $a.Click($w, $id) } }
  foreach ($v in @(460, '12'), @(461, '9'), @(462, '144')) { Step-Page "feature number $($v[0])" 125 132 { param($a, $w) $a.SetText($w, $v[0], $v[1]) } }
  foreach ($v in @(460, '601'), @(461, '0'), @(462, '29'), @(462, '')) { Step-Page "feature number $($v[0]) = '$($v[1])'" 125 132 { param($a, $w) $a.SetText($w, $v[0], $v[1]) } -Refused }
  Step-Page 'feature defaults' 125 132 { param($a, $w) $a.Click($w, 133) }
  foreach ($v in @(480, '2.5'), @(481, 'F7'), @(482, '5000'), @(483, 'none'), @(484, '3')) { Step-Page "cheat $($v[0])" 148 132 { param($a, $w) $a.SetText($w, $v[0], $v[1]) } }
  foreach ($v in @(480, '0'), @(480, '101'), @(481, 'nokey'), @(482, '0'), @(484, '101')) { Step-Page "cheat $($v[0]) = '$($v[1])'" 148 132 { param($a, $w) $a.SetText($w, $v[0], $v[1]) } -Refused }
  Step-Page 'cheat defaults' 148 132 { param($a, $w) $a.Click($w, 133) }
  Stop-All
  }
  if ($Part -eq 'display') {
  Start-Both $cExe
  foreach ($id in 140, 141, 142, 150) { Step-Page "display check $id" 135 145 { param($a, $w) $a.Click($w, $id) } }
  foreach ($v in '90', '40.5', '') { Step-Page "field of view '$v'" 135 145 { param($a, $w) $a.SetText($w, 149, $v) } }
  foreach ($v in '39', 'x') { Step-Page "field of view '$v'" 135 145 { param($a, $w) $a.SetText($w, 149, $v) } -Refused }
  $rows = @{}; $now = @{}; $wr = $rApp.Open(135); $wc = $cApp.Open(135)
  foreach ($id in 136, 137, 138, 153, 139, 151, 152, 143, 144) { $rows[$id] = $rApp.Rows($wr, $id); $now[$id] = $rApp.Row($wr, $id); Expect "row of list $id" $now[$id] $cApp.Row($wc, $id) }
  foreach ($id in 138, 153, 139, 151, 152, 143, 144) { Expect "rows of list $id" $rows[$id] $cApp.Rows($wc, $id); foreach ($i in 0..($rows[$id] - 1)) { Expect "list $id row $i" $rApp.RowText($wr, $id, $i) $cApp.RowText($wc, $id, $i) } }
  [void]$rApp.Finish($wr, 147); [void]$cApp.Finish($wc, 147)
  foreach ($id in 136, 137, 138, 153, 139, 151, 152, 143, 144) {
    $pick = 0..($rows[$id] - 1); if ($pick.Count -gt 8) { $pick = $pick[1], $pick[2], $pick[[int]($pick.Count / 2)], $pick[-1], $pick[0] }
    foreach ($i in @($pick | Where-Object { $_ -ne $now[$id] }) + $now[$id]) { Step-Page "display list $id row $i" 135 145 { param($a, $w) $a.SetRow($w, $id, $i) } }
  }
  Step-Page 'something to put back' 135 145 { param($a, $w) $a.SetRow($w, 137, 1); $a.SetRow($w, 138, 1); $a.SetRow($w, 144, 4) }
  Step-Page 'display defaults' 135 145 { param($a, $w) $a.Click($w, 146) }
  Stop-All

  # values of the ini that no list has: a row of their own, kept by Save
  $odd = (Read-Ini $cIni) -replace '(?m)^InterfaceScale=.*?\r$', "InterfaceScale=85`r" -replace '(?m)^RenderScale=.*?\r$', "RenderScale=1.25`r" -replace '(?m)^GameWidth=.*?\r$', "GameWidth=1500`r" -replace '(?m)^GameHeight=.*?\r$', "GameHeight=900`r" `
    -replace '(?m)^WindowWidth=.*?\r$', "WindowWidth=1111`r" -replace '(?m)^ExclusiveWidth=.*?\r$', "ExclusiveWidth=1234`r" -replace '(?m)^ExclusiveHeight=.*?\r$', "ExclusiveHeight=777`r" -replace '(?m)^ExclusiveRefresh=.*?\r$', "ExclusiveRefresh=61`r"
  Write-Ini $odd; $script:last = $odd
  $script:cApp = New-Object App $cExe, '', $false; $script:rApp = New-Object App $rExe, '-settings', $true
  $wc = $cApp.Open(135); $wr = $rApp.Open(135)
  foreach ($id in 138, 153, 139, 151, 152, 143, 144) { Expect "own row of list $id" $rApp.RowText($wr, $id, $rApp.Row($wr, $id)) $cApp.RowText($wc, $id, $cApp.Row($wc, $id)) }
  [void]$cApp.Finish($wc, 147); [void]$rApp.Finish($wr, 147)
  Step-Page 'own values kept' 135 145 { param($a, $w) $a.SetText($w, 149, '80') }
  Step-Page 'from an own size to a listed one' 135 145 { param($a, $w) $a.SetRow($w, 138, 0); $a.SetRow($w, 151, 0); $a.SetRow($w, 139, 0) }
  Stop-All

  }

  # ---- the key list
  if ($Part -eq 'keys') {
  Start-Both $kExe
  function Compare-List($what) {
    Expect "$what, rows" $rApp.ListRows() $cApp.ListRows()
    foreach ($r in 0..($cApp.ListRows() - 1)) { foreach ($k in 0..2) { $t = $rApp.ListText($r, $k); if ($k -eq 1) { $t = $t.Substring(0, [Math]::Min(15, $t.Length)) } # config.c cuts this column at 15
      Expect "$what, row $r column $k" $t ($cApp.ListText($r, $k) -replace '  \[SummonerFix\]$', '') } }
  }
  Compare-List 'key list at the start'
  $codes = 0x5b, 0x9d, 0xd2, 0x103, 0x104, 0x24, 0x25, 0x100, 0x101, 0x102, 0x57, 0x44, 0x10, 0x12
  foreach ($r in 0..36) {
    $code = $codes[$r % $codes.Count]; if ($r -ge 35) { $code = 0x40 + $r } # the hotkeys: keyboard keys
    Step-Main "key row $r = $('0x{0:X}' -f $code)" { param($a, $w) $a.ListSelect($r); $a.Click($w, 101); $a.Key($code) }
  }
  Step-Main 'side button as a mouse action' { param($a, $w) $a.ListSelect(33); $a.Click($w, 101); $a.Key(0x104) }
  Step-Main 'the default key itself' { param($a, $w) $a.ListSelect(0); $a.Click($w, 101); $a.Key(1) } -Same
  Step-Main 'a mouse button as a hotkey' { param($a, $w) $a.ListSelect(35); $a.Click($w, 101); $a.Key(0x101) } -Same
  Step-Main 'cancel' { param($a, $w) $a.ListSelect(3); $a.Click($w, 101); $a.Click($w, 101) } -Same
  Compare-List 'after the bindings'
  foreach ($r in 33, 25, 36) { Step-Main "clear row $r" { param($a, $w) $a.ListSelect($r); $a.Click($w, 102) } }
  $i = 0; foreach ($cmd in 'add_gold 1000', 'fps', 'kill all "x"') { $k = 0x3b + $i++; Step-Main "console command $cmd" { param($a, $w) $a.SetText($w, 112, $cmd); $a.Click($w, 113); $a.Key($k) } }
  Step-Main 'console command replaced' { param($a, $w) $a.SetText($w, 112, 'help'); $a.Click($w, 113); $a.Key(0x3c) }
  Step-Main 'no command typed' { param($a, $w) $a.SetText($w, 112, ''); $a.Click($w, 113) } -Same
  Step-Main 'console row, another key' { param($a, $w) $a.ListSelect(37); $a.Click($w, 101); $a.Key(0x41) }
  Step-Main 'console row, a key in use' { param($a, $w) $a.ListSelect(39); $a.Click($w, 101); $a.Key(0x41) }
  Compare-List 'after the console keys'
  Step-Main 'console row cleared' { param($a, $w) $a.ListSelect(37); $a.Click($w, 102) }
  Step-Main 'reset all, no' { param($a, $w) $a.ClickAnswer(103, 7) } -Same
  Step-Main 'reset all, yes' { param($a, $w) $a.ClickAnswer(103, 6) }
  Compare-List 'after reset all'
  # names of more than 7 letters: config.c cut them until 2026-12-25 ("PageDow", which nothing reads)
  foreach ($h in @(35, 0x0e, 'Backspace'), @(35, 0xd1, 'PageDown'), @(36, 0x0e, 'Backspace')) {
    Step-Main "hotkey row $($h[0]) on $($h[2])" { param($a, $w) $a.ListSelect($h[0]); $a.Click($w, 101); $a.Key($h[1]) }
    foreach ($p in $cIni, $rIni) { Expect "hotkey $($h[2]) whole" ([regex]::Matches((Read-Ini $p), "(?m)^(SpeedKey|ConfigKey)=$($h[2])\r$").Count -gt 0) 'True' }
  }
  foreach ($h in @(0xd1, 'PageDown'), @(0x0e, 'Backspace')) {
    Step-Main "console command on $($h[1])" { param($a, $w) $a.SetText($w, 112, "say $($h[1])"); $a.Click($w, 113); $a.Key($h[0]) }
    foreach ($p in $cIni, $rIni) { Expect "console key $($h[1]) whole" ((Read-Ini $p) -match "(?m)^$($h[1])=say $($h[1])\r$") 'True' }
  }
  Step-Main 'console row moved to PageDown' { param($a, $w) $a.ListSelect($a.ListRows() - 1); $a.Click($w, 101); $a.Key(0xd1) }
  Compare-List 'after the long names'
  Stop-All
  }

  # ---- the Rust window alone: no ini
  if ($Part -eq 'alone') {
  if (Test-Path $rIni) { Set-ItemProperty $rIni IsReadOnly $false; Remove-Item $rIni }
  $script:rApp = New-Object App $rExe, '-settings', $true
  Expect 'status without an ini' ($rApp.GetText($rApp.Main, 105)) "There is no summonerfix.ini yet: these are the game's defaults. The first change makes the file."
  $save = @{ 115 = 116; 120 = 122; 125 = 132; 148 = 132; 135 = 145 }
  foreach ($p in 115, 120, 125, 148, 135) { $w = $rApp.Open($p); Expect "page $p saved untouched" $rApp.Finish($w, $save[$p]) 'True' }
  $rApp.Click($rApp.Main, 110); $rApp.ListSelect(0); $rApp.Click($rApp.Main, 102)
  Expect 'no file from untouched settings' (Test-Path $rIni) 'False'
  $w = $rApp.Open(135)
  Expect 'defaults shown' ((136, 137, 138, 153, 139, 151, 152, 143, 144 | ForEach-Object { $rApp.RowText($w, $_, $rApp.Row($w, $_)) } | ForEach-Object { $_ -replace ': \d+ x \d+ ', ' ' }) -join ' | ') `
    "OpenGL (recommended) | Fullscreen (borderless, your screen's resolution) | Match my screen (recommended) | 100% (the original size) | 1600 x 1200 | The desktop's (no mode change) | Off | 1 (native) | 0.2 (default)"
  $rApp.SetRow($w, 137, 1); [void]$rApp.Finish($w, 145)
  Expect 'the first change' (Read-Ini $rIni) "[Display]`r`nMode=Window`r`n"
  $w = $rApp.Open(135); $rApp.SetRow($w, 138, 1); [void]$rApp.Finish($w, 145)
  Expect 'a size with its height' (Read-Ini $rIni) "[Display]`r`nMode=Window`r`nGameWidth=1024`r`nGameHeight=768`r`n"
  # friendly fire: a list that only the Rust window has (round 19)
  Expect 'friendly fire shown' ((0..2 | ForEach-Object { $rApp.RowText($rApp.Main, 155, $_) }) -join ' | ') 'Original | Off | On'
  $rApp.SetRow($rApp.Main, 155, 1); $rApp.Click($rApp.Main, 110)
  Expect 'friendly fire saved' ((Read-Ini $rIni) -replace '(?s)^.*(?=\[Game\])', '') "[Game]`r`nFriendlyFire=Off`r`n"
  # the script editor
  $w = $rApp.Open(125); Expect 'editor key shown' $rApp.GetText($w, 501) 'ScrollLock'; $rApp.Click($w, 500); $rApp.SetText($w, 501, ''); Expect 'editor without a key refused' $rApp.Finish($w, 132) 'False'
  $rApp.SetText($w, 501, 'MouseLeft'); Expect 'editor on a mouse button refused' $rApp.Finish($w, 132) 'False'
  $rApp.SetText($w, 501, 'F9'); Expect 'editor saved' $rApp.Finish($w, 132) 'True'
  Expect 'editor settings' ((Read-Ini $rIni) -replace '(?s)^.*(?=\[Editor\])', '') "[Editor]`r`nEnabled=1`r`nKey=F9`r`n"
  # undoing the editor's files: two made by hand as the game lists them (af63dc4c8601ec8c: its hash of "a"), one with a copy of what was there before
  $g = "$Out\r"; $list = "$g\data\editor-backups\editor-files.txt"
  New-Item -ItemType Directory -Force "$g\data\editor-backups\old" | Out-Null
  foreach ($f in "$g\x_script.tbl", "$g\x.tbl", $list) { if (Test-Path $f) { Remove-Item $f } }
  $w = $rApp.Open(125); Expect 'nothing to undo: grey' $rApp.Enabled($w, 502) 'False'; [void]$rApp.Finish($w, 134)
  [IO.File]::WriteAllText("$g\x_script.tbl", 'a'); [IO.File]::WriteAllText("$g\x.tbl", 'a'); [IO.File]::WriteAllText("$g\data\editor-backups\old\x.tbl", 'before')
  [IO.File]::WriteAllText($list, "; test`r`nx_script.tbl`twrote`t1`taf63dc4c8601ec8c`t-`r`nx.tbl`twrote`t1`taf63dc4c8601ec8c`tdata\editor-backups\old\x.tbl`r`n")
  function State { (@(foreach ($f in 'x_script.tbl', 'x.tbl') { if (Test-Path "$g\$f") { [IO.File]::ReadAllText("$g\$f") } else { '-' } }) + (Test-Path $list)) -join ' ' }
  $w = $rApp.Open(125); Expect 'something to undo' $rApp.Enabled($w, 502) 'True'
  $q = $rApp.Ask($w, 502, 2); Expect 'the question' ($q -match '^Undo .* 2 files of the game\?' -and $q -match 'Nothing is deleted') 'True'
  Expect 'Cancel changes nothing' "$(State) $($rApp.Enabled($w, 502))" 'a a True True'
  $hold = [IO.File]::Open("$g\x_script.tbl", 'Open', 'Read', 'Read')
  [void]$rApp.Ask($w, 502, 1); $s = $rApp.Said($w); $hold.Close()
  Expect 'a file in use is named' ($s -match '1 file\(s\) could not be moved' -and $s -match 'Not moved:\s+x_script\.tbl$') 'True'
  Expect 'the other one is undone' "$(State) $($rApp.Enabled($w, 502))" 'a before True True'
  [void]$rApp.Ask($w, 502, 1); $s = $rApp.Said($w); Expect 'undone' $s 'Moved 1 file(s) of the script editor to data\editor-backups; put 0 older file(s) back.'
  Expect 'all as before, button grey' "$(State) $($rApp.Enabled($w, 502))" '- before False False'
  [void]$rApp.Finish($w, 134)
  # the old switch for all fixes: ticking a fix that needs it turns it on, and the other one's line then says what the window showed
  [IO.File]::WriteAllText($rIni, "[Fixes]`r`nEnabled=0`r`nShadowSizes=1`r`nBossHeight=1`r`n")
  $w = $rApp.Open(115); Expect 'fixes under Enabled=0' (((300..303) | ForEach-Object { [int]$rApp.Checked($w, $_) }) -join '') '1000'
  $rApp.Click($w, 301); [void]$rApp.Finish($w, 116)
  Expect 'a fix without the switch' (Read-Ini $rIni) "[Fixes]`r`nEnabled=0`r`nShadowSizes=1`r`nBossHeight=1`r`nClickRadius=1`r`n"
  $w = $rApp.Open(115); $rApp.Click($w, 302); [void]$rApp.Finish($w, 116)
  Expect 'a fix with the switch' (Read-Ini $rIni) "[Fixes]`r`nEnabled=1`r`nShadowSizes=0`r`nBossHeight=1`r`nClickRadius=1`r`nDamageDice=1`r`n"
  # a file that cannot be written
  Set-ItemProperty $rIni IsReadOnly $true
  $w = $rApp.Open(148); $rApp.SetText($w, 480, '2'); Expect 'read-only file: not saved' $rApp.Finish($w, 132) 'False'
  Expect 'read-only file: said so' ($rApp.LastBox -match '^Could not write .*summonerfix\.ini \(Windows error 5\)\.$') 'True'
  [void]$rApp.Finish($w, 134); Set-ItemProperty $rIni IsReadOnly $false
  # a second start brings the open window forward and ends
  $second = Start-Process $rExe '-settings' -PassThru; Expect 'second start ends' $second.WaitForExit(5000) 'True'
  Expect 'no log written' (Test-Path "$Out\r\summonerfix.log") 'False'
  Stop-All

  }

  # ---- the texts fit
  if ($Part -eq 'fit') {
  if (Test-Path $rIni) { Remove-Item $rIni }
  foreach ($dpi in 96, 120, 144, 192) {
    $script:rApp = New-Object App $rExe, "-settings -dpi $dpi", $true
    $n = @(foreach ($t in [App]::Unfit($rApp.Main, $dpi)) { "main: $t" })
    if ($Shots) { [App]::Shot($rApp.Main, "$Out\main-$dpi.png") }
    foreach ($p in 115, 120, 125, 148, 135) { $w = $rApp.Open($p); $n += @(foreach ($t in [App]::Unfit($w, $dpi)) { "page ${p}: $t" }); if ($Shots) { [App]::Shot($w, "$Out\page$p-$dpi.png") }; [void]$rApp.Finish($w, $closeId[$p]) }
    Expect "texts that do not fit at $dpi dpi" ($n -join '; ') ''
    Stop-All
  }
  }
} finally { foreach ($a in $script:cApp, $script:rApp) { if ($a -and -not $a.P.HasExited) { $a.P.Kill() } } }
Write-Output "$script:steps checks, $script:bad different, $([int]((Get-Date) - $t0).TotalSeconds) s"
exit [int]($script:bad -gt 0)
