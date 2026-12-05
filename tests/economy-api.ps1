param([string]$BaseUrl = 'http://127.0.0.1:8082')
$ErrorActionPreference = 'Stop'
function Check($Condition, [string]$Message) { if (-not $Condition) { throw $Message }; Write-Output "OK: $Message" }
function Post([string]$Path, $Body) { Invoke-RestMethod "$BaseUrl$Path" -Method Post -ContentType 'application/json' -Body ($Body | ConvertTo-Json -Depth 20 -Compress) }
function Read-State { Invoke-RestMethod "$BaseUrl/api/game" }
function Reject([string]$Path, $Body, [int]$Code) {
    try { Post $Path $Body | Out-Null; throw 'invalid request accepted' }
    catch { Check ([int]$_.Exception.Response.StatusCode -eq $Code) "request rejected with $Code" }
}
$g = Post '/api/game/new' @{country='FRA'}
$e = $g.economy
Check ($e.profile.currency -eq 'EUR' -and [math]::Abs($e.gdp-2919900) -lt 0.0001 -and [math]::Abs($e.debt-3305300) -lt 0.0001) 'France baseline GDP and debt match historical calibration'
Check ([math]::Abs($e.accounts.revenue/$e.gdp*100-51.4) -lt 0.00001 -and [math]::Abs($e.accounts.spending/$e.gdp*100-57.2) -lt 0.00001) 'revenues and expenses reconcile to their baseline ratios'
$policy = $e.policy | ConvertTo-Json -Depth 10 | ConvertFrom-Json
$policy.vat = 25
$preview = Post '/api/economy/preview' @{policy=$policy}
$g = Read-State
Check ($preview.balance_change -gt 0 -and $g.elapsed_hours -eq 0 -and $g.economy.policy_version -eq 0 -and $g.economy.debt -eq $e.debt) 'preview is read-only and increases estimated VAT receipts'
$g = Post '/api/economy/policy' @{policy=$policy;expected_version=0}
Check ($g.economy.policy.vat -eq 20 -and $g.economy.pending.effective_hour -eq 24 -and $g.economy.policy_version -eq 1 -and $g.saved) 'vote is saved for next midnight, without immediate application'
Reject '/api/economy/policy' @{policy=$policy;expected_version=0} 409
$bad = $policy | ConvertTo-Json -Depth 10 | ConvertFrom-Json
$bad.vat = -1
Reject '/api/economy/policy' @{policy=$bad;expected_version=1} 400
$bad.vat = 25
$bad.income_rates = @(20,11,30,41,45)
Reject '/api/economy/preview' @{policy=$bad} 400
for ($i=1; $i -le 23; $i++) { $g = Post '/api/game/control' @{action='step'} }
Check ($g.elapsed_hours -eq 23 -and $g.economy.policy.vat -eq 20 -and $null -ne $g.economy.pending) 'policy remains unchanged before effective hour'
$g = Post '/api/game/control' @{action='step'}
Check ($g.elapsed_hours -eq 24 -and $g.economy.policy.vat -eq 25 -and $null -eq $g.economy.pending) 'policy applies at midnight'
$g = Post '/api/game/control' @{action='speed';speed=168}
Post '/api/game/control' @{action='resume'} | Out-Null
Start-Sleep -Milliseconds 1200
$g = Post '/api/game/control' @{action='pause'}
$e = $g.economy
Check ($g.elapsed_hours -gt 100 -and $e.real_gdp -gt $e.profile.gdp_million -and $e.inflation -gt $e.profile.inflation -and $e.ledger.receipts -gt 0) 'accelerated simulation evolves GDP, prices and executed budget'
$identity = $e.debt-$e.ledger.opening_debt-$e.cash+$e.ledger.opening_cash-$e.ledger.spending+$e.ledger.receipts
Check ([math]::Abs($identity) -lt 0.0001) 'debt and cash changes reconcile with the executed deficit'
$debt = $e.debt
Start-Sleep -Milliseconds 500
Check ((Read-State).economy.debt -eq $debt) 'pause freezes economic flows'
$g | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath .cache/economy-check-before.json -Encoding utf8
Write-Output 'Ready for restart verification: persisted economy and enacted VAT law.'
