<#
  End-to-end tests against the real Tweakr app (UI + backend) on Windows.

  Starts tweakr.exe with WebView2 remote debugging, runs each phase script
  inside the main window step by step, takes a screenshot after every step,
  and checks window behavior (close to tray, single instance, restart).
  Your config is backed up first and restored at the end.

  Usage (PowerShell on Windows):
    powershell -ExecutionPolicy Bypass -File tests\e2e\run.ps1 `
      -Exe target\x86_64-pc-windows-msvc\release\tweakr.exe -OutDir e2e-out
#>
param(
  [Parameter(Mandatory)] [string] $Exe,
  [string] $OutDir = "e2e-out",
  [int] $Port = 9229
)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms

$here = Split-Path -Parent $MyInvocation.MyCommand.Path
# Windows asks for confirmation before running an .exe from a network path
# (e.g. \\wsl.localhost\...), so run a local copy.
$local = Join-Path $env:TEMP "tweakr-e2e"
New-Item -ItemType Directory -Force -Path $local | Out-Null
Copy-Item $Exe (Join-Path $local "tweakr.exe") -Force
$Exe = Join-Path $local "tweakr.exe"
$phases = @("phase1.js", "phase2.js")
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$cfgDir = Join-Path $env:APPDATA "dev.tweakr.desktop"
$cfg = Join-Path $cfgDir "config.json"
$backup = "$cfg.e2e-backup"
if (Test-Path $cfg) { Copy-Item $cfg $backup -Force; Remove-Item $cfg }

$script:failures = 0
$script:passes = 0
function Pass($name) { $script:passes++; Write-Host "  PASS  $name" -ForegroundColor Green }
function Fail($name, $why) { $script:failures++; Write-Host "  FAIL  $name - $why" -ForegroundColor Red }

function Stop-App { Get-Process tweakr -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep -Milliseconds 500 }

# PowerShell 5.1 returns a JSON array as one object; unwrap it.
function Get-Targets { $list = Invoke-RestMethod "http://127.0.0.1:$Port/json" -TimeoutSec 2; $list | ForEach-Object { $_ } }

function Start-App {
  Stop-App
  $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$Port"
  Write-Host "  starting $Exe" -ForegroundColor DarkGray
  Start-Process -FilePath $Exe | Out-Null
  $end = (Get-Date).AddSeconds(30)
  while ((Get-Date) -lt $end) {
    try {
      $t = Get-Targets | Where-Object { $_.type -eq "page" -and $_.url -notmatch "osd" } | Select-Object -First 1
      if ($t) { return $t }
    } catch { }
    Start-Sleep -Milliseconds 300
  }
  throw "Tweakr did not start (no debuggable page on port $Port)"
}

# ---------- minimal Chrome DevTools Protocol client ----------
$script:ws = $null
$script:cdpId = 0
function Connect($url) {
  $script:ws = New-Object System.Net.WebSockets.ClientWebSocket
  $script:ws.Options.KeepAliveInterval = [TimeSpan]::FromSeconds(10)
  $script:ws.ConnectAsync([Uri]$url, [Threading.CancellationToken]::None).Wait()
}
function Receive-Message {
  $buf = New-Object byte[] 65536
  $ms = New-Object IO.MemoryStream
  do {
    $r = $script:ws.ReceiveAsync((New-Object ArraySegment[byte] (, $buf)), [Threading.CancellationToken]::None).Result
    $ms.Write($buf, 0, $r.Count)
  } while (-not $r.EndOfMessage)
  [Text.Encoding]::UTF8.GetString($ms.ToArray())
}
function Cdp($method, $params) {
  $script:cdpId++
  $id = $script:cdpId
  $msg = @{ id = $id; method = $method; params = $params } | ConvertTo-Json -Depth 20 -Compress
  $bytes = [Text.Encoding]::UTF8.GetBytes($msg)
  $script:ws.SendAsync((New-Object ArraySegment[byte] (, $bytes)), "Text", $true, [Threading.CancellationToken]::None).Wait()
  while ($true) {
    $raw = Receive-Message
    if ($raw -match "^\{`"id`":$id,") { return $raw }
  }
}
function Eval-Js($expr) {
  $raw = Cdp "Runtime.evaluate" @{ expression = $expr; awaitPromise = $true; returnByValue = $true }
  $o = $raw | ConvertFrom-Json
  if ($o.result.exceptionDetails) { throw "JS error: $($o.result.exceptionDetails.exception.description)" }
  return $o.result.result.value
}
function Screenshot($path) {
  $raw = Cdp "Page.captureScreenshot" @{ format = "png" }
  if ($raw -match '"data":"([^"]+)"') { [IO.File]::WriteAllBytes($path, [Convert]::FromBase64String($Matches[1])) }
}

function Run-Phase($file, [ref]$shot) {
  Write-Host "`n== $file" -ForegroundColor Cyan
  $target = Start-App
  Connect $target.webSocketDebuggerUrl
  $js = (Get-Content -Raw -Encoding UTF8 (Join-Path $here "helpers.js")) + "`n" + (Get-Content -Raw -Encoding UTF8 (Join-Path $here $file))
  Eval-Js $js | Out-Null
  $n = Eval-Js "window.__e2e.steps.length"
  for ($i = 0; $i -lt $n; $i++) {
    $r = Eval-Js "window.__e2e.run($i)"
    $shot.Value++
    $png = Join-Path $OutDir ("{0:D2}-{1}.png" -f $shot.Value, $r.name)
    Screenshot $png
    if ($r.ok) { Pass $r.name } else { Fail $r.name $r.error }
    if ($r.log) { Write-Host "        $($r.log)" -ForegroundColor DarkGray }
    if ($r.ps -and $r.ps.StartsWith("keys:")) {
      [System.Windows.Forms.SendKeys]::SendWait($r.ps.Substring(5))
      Start-Sleep -Milliseconds 400
    }
  }
  $script:ws.Dispose()
}

try {
  $shot = 0
  Run-Phase $phases[0] ([ref]$shot)

  # ---------- window behavior ----------
  Write-Host "`n== window behavior" -ForegroundColor Cyan
  $targets = Get-Targets
  if ($targets | Where-Object { $_.url -match "osd" }) { Pass "notice window exists" } else { Fail "notice window exists" "no osd page" }

  $p = Get-Process tweakr | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
  if ($p) { $p.CloseMainWindow() | Out-Null; Start-Sleep -Seconds 1 }
  if (Get-Process tweakr -ErrorAction SilentlyContinue) { Pass "close button keeps Tweakr in the tray" } else { Fail "close to tray" "process exited" }

  Start-Process -FilePath $Exe | Out-Null
  Start-Sleep -Seconds 3
  $count = @(Get-Process tweakr -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 }).Count
  if ($count -eq 1) { Pass "second launch reuses the running window" } else { Fail "single instance" "$count visible windows" }

  # ---------- restart: everything must be persisted ----------
  Run-Phase $phases[1] ([ref]$shot)
}
catch {
  Fail "harness" $_.Exception.Message
}
finally {
  Stop-App
  if (Test-Path $backup) { Move-Item $backup $cfg -Force } elseif (Test-Path $cfg) { Remove-Item $cfg }
  Write-Host "`n$script:passes passed, $script:failures failed. Screenshots: $OutDir"
  exit $script:failures
}
