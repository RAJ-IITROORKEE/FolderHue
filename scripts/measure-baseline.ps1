# Measures startup time and idle memory of a FolderHue release build.
#
#     . .\scripts\dev-env.ps1
#     .\scripts\measure-baseline.ps1 -Runs 20 -IdleSeconds 30
#
# Only the FolderHue process started here and its own descendants (its WebView2
# processes) are inspected. Nothing else on the machine is enumerated.
# Startup = time from the top of main() to the UI's first committed render, as
# reported by the app itself (excludes OS process creation).

param(
    [string]$Exe = 'target\release\folderhue.exe',
    [int]$Runs = 20,
    [int]$IdleSeconds = 30,
    [int]$StartupTimeoutSeconds = 30
)

$root = (Get-Location).Path
$exePath = Join-Path $root $Exe
if (-not (Test-Path -LiteralPath $exePath)) {
    throw "Executable not found: $exePath"
}
$outputDirectory = Join-Path $root '.local\tmp\bench'
New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null
$env:FOLDERHUE_BENCH = '1'

function Get-ProcessTree([int]$rootProcessId) {
    $pending = @($rootProcessId)
    $all = @()
    while ($pending.Count -gt 0) {
        $current = $pending[0]
        $pending = @($pending | Select-Object -Skip 1)
        $all += $current
        $parent = Get-CimInstance Win32_Process -Filter "ProcessId=$current" -Property ProcessId, CreationDate
        if ($null -eq $parent) {
            continue
        }
        $children = Get-CimInstance Win32_Process -Filter "ParentProcessId=$current" -Property ProcessId, CreationDate
        foreach ($child in $children) {
            # Process IDs are recycled: a real child cannot be older than its parent.
            if ($child.CreationDate -ge $parent.CreationDate) {
                $pending += [int]$child.ProcessId
            }
        }
    }
    return $all
}

function Start-FolderHue([string]$stdoutPath) {
    if (Test-Path -LiteralPath $stdoutPath) {
        Remove-Item -LiteralPath $stdoutPath
    }
    return Start-Process -FilePath $exePath -WorkingDirectory $root -RedirectStandardOutput $stdoutPath -PassThru
}

function Wait-UiReady([string]$stdoutPath) {
    $deadline = (Get-Date).AddSeconds($StartupTimeoutSeconds)
    while ((Get-Date) -lt $deadline) {
        if (Test-Path -LiteralPath $stdoutPath) {
            $match = Select-String -LiteralPath $stdoutPath -Pattern 'ui_ready_ms=(\d+)' | Select-Object -First 1
            if ($match) {
                return [int]$match.Matches[0].Groups[1].Value
            }
        }
        Start-Sleep -Milliseconds 50
    }
    return $null
}

function Stop-FolderHue($process) {
    $tree = Get-ProcessTree $process.Id
    $null = $process.CloseMainWindow()
    if (-not $process.WaitForExit(10000)) {
        Stop-Process -Id $process.Id -Force
    }
    Start-Sleep -Seconds 2
    $leftovers = @($tree | Where-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue })
    return $leftovers.Count
}

$startupSamples = @()
$leftoverCounts = @()
for ($run = 1; $run -le $Runs; $run++) {
    $stdoutPath = Join-Path $outputDirectory "startup-$run.txt"
    $process = Start-FolderHue $stdoutPath
    $elapsed = Wait-UiReady $stdoutPath
    if ($null -eq $elapsed) {
        Write-Host "run ${run}: UI ready signal not received"
    } else {
        $startupSamples += $elapsed
    }
    $leftoverCounts += Stop-FolderHue $process
}

$sorted = @($startupSamples | Sort-Object)
if ($sorted.Count -gt 0) {
    $median = $sorted[[int][math]::Floor(($sorted.Count - 1) / 2)]
    $p95 = $sorted[[int][math]::Ceiling($sorted.Count * 0.95) - 1]
    Write-Host "startup_runs=$($sorted.Count) first_ms=$($startupSamples[0]) median_ms=$median p95_ms=$p95 min_ms=$($sorted[0]) max_ms=$($sorted[-1])"
    Write-Host "startup_samples_ms=$($startupSamples -join ',')"
}
Write-Host "processes_left_after_exit_max=$(($leftoverCounts | Measure-Object -Maximum).Maximum)"

# Idle memory of the app and its WebView2 descendants.
$stdoutPath = Join-Path $outputDirectory 'idle.txt'
$process = Start-FolderHue $stdoutPath
$null = Wait-UiReady $stdoutPath
Start-Sleep -Seconds $IdleSeconds
$tree = Get-ProcessTree $process.Id
$totalPrivateWorkingSet = 0
$totalPrivateBytes = 0
foreach ($processId in $tree) {
    $counters = Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter "IDProcess=$processId" -Property Name, WorkingSetPrivate, PrivateBytes
    foreach ($counter in $counters) {
        $totalPrivateWorkingSet += [long]$counter.WorkingSetPrivate
        $totalPrivateBytes += [long]$counter.PrivateBytes
        Write-Host ("  {0,-22} private_ws_mib={1,7:N1} private_bytes_mib={2,7:N1}" -f $counter.Name, ($counter.WorkingSetPrivate / 1MB), ($counter.PrivateBytes / 1MB))
    }
}
Write-Host ("idle_after_s={0} processes={1} total_private_ws_mib={2:N1} total_private_bytes_mib={3:N1}" -f $IdleSeconds, $tree.Count, ($totalPrivateWorkingSet / 1MB), ($totalPrivateBytes / 1MB))
$leftover = Stop-FolderHue $process
Write-Host "processes_left_after_exit=$leftover"
Write-Host "exe_bytes=$((Get-Item -LiteralPath $exePath).Length)"
