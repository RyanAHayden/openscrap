# F82, after run.ps1: the unpacked download on a project file with real pictures.
$ErrorActionPreference = 'Stop'
$app = (Get-ChildItem C:\f82\with -Directory).FullName
$user = (Get-CimInstance Win32_ComputerSystem).UserName
$action = New-ScheduledTaskAction -Execute (Get-Command python).Source -Argument "C:\f82\ui.py $app pictures 30 C:\f82\project\embel.sbm"
$who = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive
Register-ScheduledTask -TaskName f82 -Action $action -Principal $who -Force | Out-Null
Start-ScheduledTask f82
$end = (Get-Date).AddSeconds(120)
while (-not (Test-Path C:\f82\pictures.done) -and (Get-Date) -lt $end) { Start-Sleep 2 }
Get-Content C:\f82\pictures.txt
Unregister-ScheduledTask f82 -Confirm:$false
