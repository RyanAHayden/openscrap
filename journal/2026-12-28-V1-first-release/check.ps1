# Installs the released setup.exe, starts openscrap from its Start menu entry, lists the windows, takes a picture,
# then uninstalls. Runs in the console session, started by start.ps1.
$ErrorActionPreference = 'Continue'
Start-Transcript C:\v1\log.txt -Force | Out-Null
$i = Start-Process C:\v1\setup.exe -ArgumentList '/S' -Wait -PassThru
"install exit: $($i.ExitCode)"
$dir = "$env:LOCALAPPDATA\Programs\openscrap"
Get-ChildItem $dir -Name
Start-Process "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\openscrap.lnk"
Start-Sleep 40
Get-Process openscrap -ErrorAction SilentlyContinue | ForEach-Object { "openscrap runs, window: '$($_.MainWindowTitle)'" }
$id = (Get-Process openscrap -ErrorAction SilentlyContinue).Id
$console = Get-CimInstance Win32_Process -Filter "Name='conhost.exe' OR Name='OpenConsole.exe'" | Where-Object ParentProcessId -eq $id
"console windows of openscrap: $(@($console).Count)"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$p = New-Object System.Drawing.Bitmap $b.Width, $b.Height
[System.Drawing.Graphics]::FromImage($p).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
$p.Save('C:\v1\screen.png')
Get-Process openscrap -ErrorAction SilentlyContinue | Stop-Process
Start-Sleep 3
Start-Process "$dir\uninstall.exe" -ArgumentList '/S' -Wait
Start-Sleep 8
"left after uninstall: $(Test-Path "$dir\openscrap.exe")"
Stop-Transcript | Out-Null
'done' | Set-Content C:\v1\done.txt
