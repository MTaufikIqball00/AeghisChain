param(
    [Parameter(Mandatory = $true, Position = 0)]
    [ValidateSet("setup", "start", "stop", "restart", "status", "logs", "health-check")]
    [string]$Action
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$PidDir = Join-Path $Root ".pids"
$LogDir = Join-Path $Root "logs"
$DataDir = Join-Path $Root "data"
$EnvFile = Join-Path $Root ".env"
$EnvExample = Join-Path $Root ".env.example"

function Load-Env {
    $vars = @{
        API_HOST = "127.0.0.1"
        API_PORT = "8100"
        FRONTEND_PORT = "3100"
    }
    if (Test-Path $EnvFile) {
        Get-Content $EnvFile | ForEach-Object {
            $line = $_.Trim()
            if ($line -and -not $line.StartsWith("#") -and $line.Contains("=")) {
                $parts = $line.Split("=", 2)
                $vars[$parts[0].Trim()] = $parts[1].Trim()
            }
        }
    }
    return $vars
}

function Test-PortInUse([int]$Port) {
    $conn = Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue
    return ($null -ne $conn)
}

function Get-TrackedPid([string]$Name) {
    $file = Join-Path $PidDir "$Name.pid"
    if (-not (Test-Path $file)) { return $null }
    $raw = (Get-Content $file -Raw).Trim()
    if (-not $raw) { return $null }
    $procId = [int]$raw
    $proc = Get-Process -Id $procId -ErrorAction SilentlyContinue
    if ($null -eq $proc) {
        Remove-Item $file -Force -ErrorAction SilentlyContinue
        return $null
    }
    return $procId
}

function Stop-TrackedService([string]$Name) {
    $procId = Get-TrackedPid $Name
    if ($procId) {
        Write-Host "Stopping $Name (PID $procId)..."
        Stop-Process -Id $procId -Force -ErrorAction SilentlyContinue
        Remove-Item (Join-Path $PidDir "$Name.pid") -Force -ErrorAction SilentlyContinue
        Write-Host "$Name stopped."
    } else {
        Write-Host "$Name is not running (no tracked PID)."
    }
}

$cfg = Load-Env
$ApiPort = [int]$cfg["API_PORT"]
$FrontendPort = [int]$cfg["FRONTEND_PORT"]
$ApiHost = $cfg["API_HOST"]

switch ($Action) {
    "setup" {
        New-Item -ItemType Directory -Force -Path $PidDir, $LogDir, $DataDir | Out-Null
        if (-not (Test-Path $EnvFile)) {
            Copy-Item $EnvExample $EnvFile
            Write-Host "Created .env from .env.example"
        }
        Write-Host "Checking toolchain..."
        foreach ($cmd in @("rustc", "cargo", "node", "npm")) {
            if (-not (Get-Command $cmd -ErrorAction SilentlyContinue)) {
                throw "Missing required tool: $cmd"
            }
        }
        Write-Host "Building Rust backend..."
        Push-Location $Root
        cargo build --bin aegis-api
        Pop-Location
        if (Test-Path (Join-Path $Root "apps/dashboard/package.json")) {
            Write-Host "Installing dashboard dependencies..."
            Push-Location (Join-Path $Root "apps/dashboard")
            npm install
            Pop-Location
        }
        Write-Host "Setup complete."
    }
    "start" {
        New-Item -ItemType Directory -Force -Path $PidDir, $LogDir, $DataDir | Out-Null
        if (-not (Test-Path $EnvFile)) { Copy-Item $EnvExample $EnvFile }

        if (Get-TrackedPid "api") {
            Write-Host "API already running (PID $(Get-TrackedPid 'api'))."
        } elseif (Test-PortInUse $ApiPort) {
            throw "Port $ApiPort is occupied by an unrelated process. Update API_PORT in .env."
        } else {
            $apiExe = Join-Path $Root "target/debug/aegis-api.exe"
            if (-not (Test-Path $apiExe)) {
                Push-Location $Root; cargo build --bin aegis-api; Pop-Location
            }
            $apiOut = Join-Path $LogDir "api.out.log"
            $apiErr = Join-Path $LogDir "api.err.log"
            $p = Start-Process -FilePath $apiExe -WorkingDirectory $Root -RedirectStandardOutput $apiOut -RedirectStandardError $apiErr -PassThru -WindowStyle Hidden
            Set-Content (Join-Path $PidDir "api.pid") $p.Id
            Write-Host "Started Rust API (PID $($p.Id)), waiting for readiness..."
            $ready = $false
            for ($i = 0; $i -lt 30; $i++) {
                Start-Sleep -Milliseconds 500
                try {
                    $r = Invoke-RestMethod "http://${ApiHost}:${ApiPort}/ready" -TimeoutSec 2
                    if ($r.status -eq "ready") { $ready = $true; break }
                } catch {}
            }
            if (-not $ready) { throw "Rust API failed readiness check on http://${ApiHost}:${ApiPort}/ready" }
            Write-Host "Rust API READY: http://${ApiHost}:${ApiPort}"
        }

        $dashDir = Join-Path $Root "apps/dashboard"
        if (Test-Path (Join-Path $dashDir "package.json")) {
            if (Get-TrackedPid "dashboard") {
                Write-Host "Dashboard already running (PID $(Get-TrackedPid 'dashboard'))."
            } elseif (Test-PortInUse $FrontendPort) {
                throw "Port $FrontendPort is occupied by an unrelated process. Update FRONTEND_PORT in .env."
            } else {
                $feOut = Join-Path $LogDir "dashboard.out.log"
                $feErr = Join-Path $LogDir "dashboard.err.log"
                $p2 = Start-Process -FilePath "npm.cmd" -ArgumentList "run","dev","--","-p","$FrontendPort","-H","127.0.0.1" -WorkingDirectory $dashDir -RedirectStandardOutput $feOut -RedirectStandardError $feErr -PassThru -WindowStyle Hidden
                Set-Content (Join-Path $PidDir "dashboard.pid") $p2.Id
                Write-Host "Started Dashboard (PID $($p2.Id)) on http://127.0.0.1:${FrontendPort}"
            }
        }
    }
    "stop" {
        Stop-TrackedService "dashboard"
        Stop-TrackedService "api"
    }
    "restart" {
        & $PSCommandPath stop
        & $PSCommandPath start
    }
    "status" {
        $apiPid = Get-TrackedPid "api"
        $fePid = Get-TrackedPid "dashboard"
        Write-Host ("Rust API   : " + ($(if ($apiPid) { "RUNNING (PID $apiPid) -> http://${ApiHost}:${ApiPort}" } else { "STOPPED" })))
        Write-Host ("Dashboard  : " + ($(if ($fePid) { "RUNNING (PID $fePid) -> http://127.0.0.1:${FrontendPort}" } else { "STOPPED" })))
    }
    "logs" {
        foreach ($f in @("api.out.log", "api.err.log", "dashboard.out.log", "dashboard.err.log")) {
            $path = Join-Path $LogDir $f
            if (Test-Path $path) {
                Write-Host "=== $f (last 30 lines) ==="
                Get-Content $path -Tail 30
            }
        }
    }
    "health-check" {
        $apiHealth = Invoke-RestMethod "http://${ApiHost}:${ApiPort}/api/v1/system/health" -TimeoutSec 4
        Write-Host "API Health OK: version=$($apiHealth.version) network=$($apiHealth.network.name)"
        try {
            $fe = Invoke-WebRequest "http://127.0.0.1:${FrontendPort}" -UseBasicParsing -TimeoutSec 4
            Write-Host "Dashboard HTTP Status: $($fe.StatusCode)"
        } catch {
            Write-Host "Dashboard not reachable on port ${FrontendPort}: $($_.Exception.Message)"
        }
    }
}
