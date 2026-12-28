$a = New-ScheduledTaskAction -Execute powershell.exe -Argument "-NoProfile -ExecutionPolicy Bypass -File C:\f95a\$($args[0])"
$p = New-ScheduledTaskPrincipal -UserId (Get-CimInstance Win32_ComputerSystem).UserName -LogonType Interactive -RunLevel Limited
Remove-Item C:\f95a\done.txt -ErrorAction SilentlyContinue
Register-ScheduledTask -TaskName f95a -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask f95a
$end = (Get-Date).AddSeconds(300)
while (-not (Test-Path C:\f95a\done.txt) -and (Get-Date) -lt $end) { Start-Sleep 2 }
Unregister-ScheduledTask f95a -Confirm:$false
Get-Content C:\f95a\log.txt
