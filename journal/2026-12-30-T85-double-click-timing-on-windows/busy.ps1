# 12 busy loops while the program runs, then they are stopped. Args: program, then its test filter.
param([string]$exe, [string]$filter = "", [int]$loops = 12)
$env:OPENSCRAP_REQUIRE_GPU = "1"; $env:RUST_BACKTRACE = "0"
Set-Location C:\t85
$ps = @()
for ($i = 0; $i -lt $loops; $i++) { $ps += Start-Process powershell -ArgumentList '-NoProfile','-Command','while($true){}' -PassThru -WindowStyle Hidden }
if ($loops) { Start-Sleep 5; "load: " + (Get-CimInstance Win32_Processor | Measure-Object LoadPercentage -Average).Average }
$from = Get-Date
$a = @("--nocapture", "--test-threads=1"); if ($filter) { $a += $filter.Split(",") }
cmd /c "$exe $($a -join ' ') 2>&1"
"exit $LASTEXITCODE after $([int]((Get-Date) - $from).TotalSeconds) s, loops $loops"
$ps | ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
