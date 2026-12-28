# F95a: installs, runs, updates and removes openscrap with the installer. Runs in C:\f95a as a scheduled task without
# admin rights, in the console session. Writes log.txt, and done.txt at the end.
$log = 'C:\f95a\log.txt'
function Say($text) { $text | Out-String -Width 200 | Add-Content $log }
$docs = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'openscrap'
$settings = "$env:APPDATA\openscrap"
$app = "$env:LOCALAPPDATA\Programs\openscrap"
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\openscrap'
$link = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\openscrap.lnk"
function Setup($name) {
    $run = Start-Process "C:\f95a\$name" /S -PassThru; $run.WaitForExit(120000) | Out-Null
    Say "$name /S: exit $($run.ExitCode)"
}
function Look {
    Say (Get-ItemProperty $key -ErrorAction SilentlyContinue | Format-List Display*, Publisher, *Uninstall*, Install*, Est*, No*)
    Say (Get-ChildItem $app -Recurse -File -ErrorAction SilentlyContinue | Format-Table FullName, Length, LastWriteTime -AutoSize)
    Say "Start menu entry: $(Test-Path $link)"
}
$who = New-Object Security.Principal.WindowsPrincipal ([Security.Principal.WindowsIdentity]::GetCurrent())
Say "admin rights: $($who.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator))"
Say "there before: documents $(Test-Path $docs), settings $(Test-Path $settings), program $(Test-Path $app)"
New-Item -ItemType Directory -Force "$docs\Projects\F95a", $settings | Out-Null
Set-Content "$docs\Projects\F95a\F95a.sbm" 'stand-in'
if (-not (Test-Path "$settings\settings")) { Set-Content "$settings\settings" 'extras =' }

Say '== an older version'; Setup 'old-setup.exe'; Look
Say "runs: $(& "$app\openscrap.exe" --version) exit $LASTEXITCODE"
$shell = New-Object -ComObject WScript.Shell; $to = $shell.CreateShortcut($link)
Say "the entry starts $($to.TargetPath) in $($to.WorkingDirectory)"
Set-Content "$app\mine.txt" 'put there by the user'

Say '== over it while openscrap is open'
$open = Start-Process "$app\openscrap.exe" -PassThru; Start-Sleep 8
Setup 'setup.exe'
Say "version in the list: $((Get-ItemProperty $key).DisplayVersion)"
$open.Kill(); $open.WaitForExit(); Start-Sleep 2

Say '== over it'; Setup 'setup.exe'; Look
Say "runs: $(& "$app\openscrap.exe" --version) exit $LASTEXITCODE"

Say '== uninstall'
$quiet = (Get-ItemProperty $key).QuietUninstallString
Say $quiet
cmd /c $quiet
$end = (Get-Date).AddSeconds(60)
while ((Test-Path $key) -and (Get-Date) -lt $end) { Start-Sleep 1 }
Start-Sleep 2
Look
Say "app list entry: $(Test-Path $key)"
Say "documents: $(Get-Content "$docs\Projects\F95a\F95a.sbm")"
Say "settings: $(Get-ChildItem $settings | ForEach-Object Name)"
Remove-Item "$app\mine.txt"; Remove-Item $app
Set-Content C:\f95a\done.txt done
