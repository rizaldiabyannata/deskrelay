# Padanan load.py untuk Windows 10/11 (LD-1605). Hanya angka persentase yang dicetak.
# Pakai: powershell -NoProfile -File scripts\f16\load.ps1 <label> <detik>
# Belum pernah dijalankan: belum ada mesin Windows.
param([Parameter(Mandatory)][string]$Label, [Parameter(Mandatory)][int]$Seconds)
$Label = ($Label -replace '[^A-Za-z0-9_-]', '')
if ($Label.Length -gt 32) { $Label = $Label.Substring(0, 32) }
$cpu = @(); $gpu = @()
$paths = '\Processor(_Total)\% Processor Time', '\GPU Engine(*engtype_3D)\Utilization Percentage'
Get-Counter -Counter $paths -SampleInterval 1 -MaxSamples ([Math]::Max(1, $Seconds)) -ErrorAction SilentlyContinue |
  ForEach-Object {
    $s = $_.CounterSamples
    $cpu += ($s | Where-Object Path -like '*processor(_total)*').CookedValue
    # Counter GPU dibagi per proses; jumlahkan semua instans 3D per sampel, batasi 100.
    $g = ($s | Where-Object Path -like '*gpu engine*' | Measure-Object CookedValue -Sum).Sum
    if ($null -ne $g) { $gpu += [Math]::Min(100, $g) }
  }
function Summary($xs) {
  if (-not $xs.Count) { return @($null, $null) }
  $s = $xs | Sort-Object; $n = $s.Count; $m = [Math]::Floor($n / 2)
  $p50 = if ($n % 2) { $s[$m] } else { ($s[$m - 1] + $s[$m]) / 2 }
  $p95 = $s[[Math]::Max(0, [Math]::Ceiling(0.95 * $n) - 1)]
  @([Math]::Round($p50, 1), [Math]::Round($p95, 1))
}
$c = Summary $cpu; $g = Summary $gpu
[ordered]@{ label = $Label; n = $cpu.Count; interval_s = 1; cpu_p50 = $c[0]; cpu_p95 = $c[1]; gpu_p50 = $g[0]; gpu_p95 = $g[1] } |
  ConvertTo-Json -Compress
