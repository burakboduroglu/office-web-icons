# Installs the tool, shows sample Office files in Explorer, saves screenshots, uninstalls.
# Meant for the CI runner: it needs an interactive desktop and changes the current user's registry.
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$OutDir
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Native -Name User32 -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool ShowWindow(System.IntPtr hWnd, int nCmdShow);
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(System.IntPtr hWnd);
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, System.UIntPtr extra);
'@

function Save-Screen($name) {
    $area = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bitmap = [System.Drawing.Bitmap]::new($area.Width, $area.Height)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
        $bitmap.Save((Join-Path $OutDir $name), [System.Drawing.Imaging.ImageFormat]::Png)
        Write-Host "saved $name ($($area.Width)x$($area.Height))"
    } finally {
        $graphics.Dispose()
        $bitmap.Dispose()
    }
}

# Right-clicks empty folder space below the icons.
function Open-ContextMenu {
    $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    [Native.User32]::SetCursorPos([int]($screen.Width / 2), [int]($screen.Height * 0.6)) | Out-Null
    [Native.User32]::mouse_event(0x0008, 0, 0, 0, [System.UIntPtr]::Zero) # right button down
    [Native.User32]::mouse_event(0x0010, 0, 0, 0, [System.UIntPtr]::Zero) # right button up
    Start-Sleep -Seconds 3
}

New-Item -ItemType Directory -Force $OutDir | Out-Null
$samples = Join-Path $env:RUNNER_TEMP 'office-samples'
New-Item -ItemType Directory -Force $samples | Out-Null
foreach ($ext in 'docx', 'doc', 'xlsx', 'xls', 'pptx', 'ppt') {
    New-Item -ItemType File -Force (Join-Path $samples "sample-$ext.$ext") | Out-Null
}

$shell = New-Object -ComObject Shell.Application
$window = $null
try {
    # install sends SHChangeNotify; ie4uinit also refreshes Explorer's icon cache
    & $Exe install --browser "$env:SystemRoot\System32\notepad.exe"
    if ($LASTEXITCODE -ne 0) { throw "install failed with exit code $LASTEXITCODE" }
    ie4uinit.exe -show

    $shell.MinimizeAll()
    Start-Sleep -Seconds 2
    Start-Process explorer.exe $samples
    for ($i = 0; $i -lt 30 -and -not $window; $i++) {
        Start-Sleep -Seconds 1
        $window = $shell.Windows() | Where-Object { $_.Document.Folder.Self.Path -eq $samples } | Select-Object -First 1
    }

    if ($window) {
        $handle = [System.IntPtr][long]$window.HWND
        [Native.User32]::ShowWindow($handle, 3) | Out-Null # maximize
        [Native.User32]::SetForegroundWindow($handle) | Out-Null
        $window.Document.CurrentViewMode = 1 # icon view
        $window.Document.IconSize = 96
    } else {
        Write-Host '::warning::Explorer window not found; capturing the screen as it is'
    }
    Start-Sleep -Seconds 5
    # Explorer only repaints at the new icon size after some interaction, so open and close
    # a context menu first, or the icons in the shot stay small.
    if ($window) {
        Open-ContextMenu
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
        Start-Sleep -Seconds 2
    }
    Save-Screen 'explorer-icons.png'

    # Best effort: right-click empty folder space, then open the New submenu from the keyboard.
    # The Windows 11 context menu has no letter accelerators; New is its fourth item
    # (View, Sort by, Group by, New); the first Down already lands on Sort by.
    if ($window) {
        Open-ContextMenu
        [System.Windows.Forms.SendKeys]::SendWait('{DOWN 3}{RIGHT}')
        Start-Sleep -Seconds 3
        Save-Screen 'explorer-new-menu.png'
        [System.Windows.Forms.SendKeys]::SendWait('{ESC}{ESC}')
    }
} finally {
    if ($window) { $window.Quit() }
    & $Exe uninstall
}
