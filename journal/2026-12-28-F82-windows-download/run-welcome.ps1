# F82: unpacks the download in C:\f82 and starts it with no arguments, nothing forced, as a double-click does.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Expand-Archive C:\f82\openscrap.zip C:\f82\with -Force
$app = (Get-ChildItem C:\f82\with -Directory).FullName
$user = (Get-CimInstance Win32_ComputerSystem).UserName
$action = New-ScheduledTaskAction -Execute (Get-Command python).Source -Argument "C:\f82\ui.py $app welcome 30"
$who = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive
Register-ScheduledTask -TaskName f82 -Action $action -Principal $who -Force | Out-Null
Start-ScheduledTask f82
$end = (Get-Date).AddSeconds(120)
while (-not (Test-Path C:\f82\welcome.done) -and (Get-Date) -lt $end) { Start-Sleep 2 }
Get-Content C:\f82\welcome.txt
Unregister-ScheduledTask f82 -Confirm:$false
