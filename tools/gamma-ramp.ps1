# gamma-ramp.ps1 - save, compare and restore the monitor's gamma ramp (testing only; round 14, 2026-12-22).
#
# The 64-bit build's [Display] Brightness=Ramp (and Auto when the shader pass fails) sets the monitor's gamma ramp
# with SetDeviceGammaRamp (src/decomp/modern/gamma.cpp) and puts it back at exit. A run that crashes or is stopped
# from outside can leave the ramp changed. This guard keeps the ramp of before a block of runs and checks it after each.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/gamma-ramp.ps1 save    FILE   the current ramp to FILE (1536 bytes: R, G, B, 256 WORDs each)
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/gamma-ramp.ps1 compare FILE   exit 0 if the current ramp equals FILE, 1 if it differs
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/gamma-ramp.ps1 restore FILE   set FILE's ramp, then compare again (exit 0 if it took)
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/gamma-ramp.ps1 show           the current ramp's hash and a few entries
# The ramp is the primary display's (GetDC(NULL)), the one the game sets.
param([Parameter(Mandatory = $true)][ValidateSet("save", "compare", "restore", "show")][string]$Action, [string]$File)

Add-Type -Namespace GammaGuard -Name Native -MemberDefinition @'
[DllImport("user32.dll")] public static extern System.IntPtr GetDC(System.IntPtr hwnd);
[DllImport("user32.dll")] public static extern int ReleaseDC(System.IntPtr hwnd, System.IntPtr dc);
[DllImport("gdi32.dll")] public static extern bool GetDeviceGammaRamp(System.IntPtr dc, ushort[] ramp);
[DllImport("gdi32.dll")] public static extern bool SetDeviceGammaRamp(System.IntPtr dc, ushort[] ramp);
'@

function Get-Ramp {
    $ramp = New-Object 'UInt16[]' 768
    $dc = [GammaGuard.Native]::GetDC([IntPtr]::Zero)
    try { if (-not [GammaGuard.Native]::GetDeviceGammaRamp($dc, $ramp)) { throw "GetDeviceGammaRamp failed" } }
    finally { [void][GammaGuard.Native]::ReleaseDC([IntPtr]::Zero, $dc) }
    return ,$ramp
}
function ConvertTo-RampBytes([UInt16[]]$ramp) { $b = New-Object 'Byte[]' 1536; [Buffer]::BlockCopy($ramp, 0, $b, 0, 1536); return ,$b }
function Get-RampHash([UInt16[]]$ramp) {
    $sha = [Security.Cryptography.SHA256]::Create()
    return ([BitConverter]::ToString($sha.ComputeHash((ConvertTo-RampBytes $ramp))) -replace '-', '').Substring(0, 16).ToLower()
}
function Read-RampFile([string]$path) {
    $b = [IO.File]::ReadAllBytes($path)
    if ($b.Length -ne 1536) { throw "$path is not a saved ramp (1536 bytes)" }
    $ramp = New-Object 'UInt16[]' 768; [Buffer]::BlockCopy($b, 0, $ramp, 0, 1536); return ,$ramp
}
function Test-Same([UInt16[]]$a, [UInt16[]]$b) { for ($i = 0; $i -lt 768; $i++) { if ($a[$i] -ne $b[$i]) { return $false } }; return $true }

if ($Action -ne "show" -and -not $File) { Write-Output "gamma-ramp: $Action needs a FILE"; exit 2 }
$cur = Get-Ramp
switch ($Action) {
    "show" { Write-Output ("gamma-ramp: current {0}; R[0]={1} R[128]={2} R[255]={3}" -f (Get-RampHash $cur), $cur[0], $cur[128], $cur[255]); exit 0 }
    "save" { [IO.File]::WriteAllBytes($File, (ConvertTo-RampBytes $cur)); Write-Output "gamma-ramp: saved $(Get-RampHash $cur) to $File"; exit 0 }
    "compare" {
        $want = Read-RampFile $File
        if (Test-Same $cur $want) { Write-Output "gamma-ramp: same ($(Get-RampHash $cur))"; exit 0 }
        Write-Output "gamma-ramp: DIFFERS: current $(Get-RampHash $cur), saved $(Get-RampHash $want)"; exit 1
    }
    "restore" {
        $want = Read-RampFile $File
        if (Test-Same $cur $want) { Write-Output "gamma-ramp: already the saved ramp ($(Get-RampHash $cur))"; exit 0 }
        $dc = [GammaGuard.Native]::GetDC([IntPtr]::Zero)
        try { $ok = [GammaGuard.Native]::SetDeviceGammaRamp($dc, $want) } finally { [void][GammaGuard.Native]::ReleaseDC([IntPtr]::Zero, $dc) }
        $now = Get-Ramp
        if ($ok -and (Test-Same $now $want)) { Write-Output "gamma-ramp: RESTORED (was $(Get-RampHash $cur), now $(Get-RampHash $now))"; exit 0 }
        Write-Output "gamma-ramp: RESTORE FAILED (SetDeviceGammaRamp -> $ok; now $(Get-RampHash $now), wanted $(Get-RampHash $want))"; exit 1
    }
}
