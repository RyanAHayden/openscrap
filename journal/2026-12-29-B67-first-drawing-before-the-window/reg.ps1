$a = New-ScheduledTaskAction -Execute cmd.exe -Argument "/c C:\t73\job.cmd"
$p = New-ScheduledTaskPrincipal -UserId runner -LogonType Interactive
Register-ScheduledTask -TaskName b67 -Action $a -Principal $p -Force | Out-Null
