# Development tool: starts a FoldRune build with one sandbox folder, saves a
# picture of FoldRune's own window to a PNG and closes it again.
#
#     . .\scripts\dev-env.ps1
#     .\scripts\capture-window.ps1 -Output .local\tmp\window.png
#
# Only FoldRune's window is captured (PrintWindow on its handle), never the
# screen or other applications.

param(
    [string]$Exe = 'target\release\foldrune.exe',
    [string]$Output = '.local\tmp\window.png',
    [int]$WaitSeconds = 6
)

$root = (Get-Location).Path
$folder = Join-Path $root 'fixtures\sandbox\capture\Sample Folder'
New-Item -ItemType Directory -Force -Path $folder | Out-Null

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class FoldRuneCapture {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr deviceContext, uint flags);
}
'@

# Without this, window sizes are reported in scaled units and the picture is cropped.
[void][FoldRuneCapture]::SetProcessDPIAware()

$process = Start-Process -FilePath (Join-Path $root $Exe) -ArgumentList "`"$folder`"" -WorkingDirectory $root -PassThru
Start-Sleep -Seconds $WaitSeconds
$process.Refresh()
$window = $process.MainWindowHandle
if ($window -eq [IntPtr]::Zero) {
    Stop-Process -Id $process.Id -Force
    throw 'FoldRune window not found.'
}

$rect = New-Object FoldRuneCapture+Rect
[void][FoldRuneCapture]::GetWindowRect($window, [ref]$rect)
$bitmap = New-Object System.Drawing.Bitmap ($rect.Right - $rect.Left), ($rect.Bottom - $rect.Top)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$deviceContext = $graphics.GetHdc()
# 2 = PW_RENDERFULLCONTENT, needed for WebView2 content.
[void][FoldRuneCapture]::PrintWindow($window, $deviceContext, 2)
$graphics.ReleaseHdc($deviceContext)
$graphics.Dispose()
$bitmap.Save((Join-Path $root $Output), [System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()

[void]$process.CloseMainWindow()
if (-not $process.WaitForExit(10000)) {
    Stop-Process -Id $process.Id -Force
}
Write-Host "Saved $Output"
