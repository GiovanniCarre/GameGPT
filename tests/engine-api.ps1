param([string]$BaseUrl = 'http://127.0.0.1:8082')
$ErrorActionPreference = 'Stop'
function Check($Condition, [string]$Message) { if (-not $Condition) { throw $Message }; Write-Output "OK: $Message" }
function Post([string]$Path, $Body) { Invoke-RestMethod "$BaseUrl$Path" -Method Post -ContentType 'application/json' -Body ($Body | ConvertTo-Json -Compress) }
function Read-State { Invoke-RestMethod "$BaseUrl/api/game" }
function Date-Iso($Value) { ([datetime]$Value).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ') }
$state = Read-State
Check (-not $state.has_game) 'isolated engine starts without a game'
try { Post '/api/game/new' @{country='INVALID'} | Out-Null; throw 'invalid country accepted' } catch { Check ($_.Exception.Response.StatusCode.value__ -eq 400) 'invalid country rejected' }
$state = Post '/api/game/new' @{country='FRA'}
Check ($state.country.code -eq 'FRA' -and (Date-Iso $state.date) -eq '2026-01-01T00:00:00Z' -and -not $state.running -and $state.saved) 'France starts paused on January 1st and is persisted'
$state = Post '/api/game/control' @{action='step'}
Check ($state.elapsed_hours -eq 1 -and (Date-Iso $state.date) -eq '2026-01-01T01:00:00Z') 'manual step advances exactly one hour'
$state = Post '/api/game/control' @{action='speed';speed=24}
Check ($state.speed -eq 24) 'speed is stored in the native engine'
Post '/api/game/control' @{action='resume'} | Out-Null
Start-Sleep -Milliseconds 1200
$state = Post '/api/game/control' @{action='pause'}
Check ($state.elapsed_hours -ge 20 -and $state.elapsed_hours -le 55) 'accelerated real time advances full game hours'
$hours = $state.elapsed_hours
Start-Sleep -Milliseconds 700
Check ((Read-State).elapsed_hours -eq $hours) 'paused time remains stable'
try { Post '/api/game/control' @{action='speed';speed=999} | Out-Null; throw 'invalid speed accepted' } catch { Check ($_.Exception.Response.StatusCode.value__ -eq 400) 'invalid speed rejected' }
$state = Post '/api/game/new' @{country='JPN'}
Check ($state.country.code -eq 'JPN' -and $state.elapsed_hours -eq 0 -and (Date-Iso $state.date) -eq '2026-01-01T00:00:00Z') 'a different country resets the scenario'
$state = Post '/api/game/control' @{action='step'}
$state | ConvertTo-Json -Compress | Set-Content -LiteralPath .cache/engine-check-before.json
Write-Output 'Ready for restart verification: Japan, January 1st, 01:00, paused.'
