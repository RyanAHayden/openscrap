# B49: runs a driver in the VM's console session, as its user. Arguments: the driver (ui.py or more.py), and the folder
# with setup.exe, which gets the answers.
$a = New-ScheduledTaskAction -Execute (Get-Command pythonw.exe).Source -Argument "C:\b49\$($args[0]) $($args[1])" -WorkingDirectory C:\b49
$p = New-ScheduledTaskPrincipal -UserId (Get-CimInstance Win32_ComputerSystem).UserName -LogonType Interactive -RunLevel Limited
Remove-Item C:\b49\done.txt -ErrorAction SilentlyContinue
Register-ScheduledTask -TaskName b49 -Action $a -Principal $p -Force | Out-Null
Start-ScheduledTask b49
$end = (Get-Date).AddSeconds(400)
while (-not (Test-Path C:\b49\done.txt) -and (Get-Date) -lt $end) { Start-Sleep 2 }
Unregister-ScheduledTask b49 -Confirm:$false
Get-Content "C:\b49\$($args[1])\log.txt"
