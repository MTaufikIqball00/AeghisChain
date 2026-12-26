$ErrorActionPreference = "Stop"
$Base = "http://127.0.0.1:8100"

Write-Host "1. Checking /health and /ready..."
$h = Invoke-RestMethod "$Base/health"
$r = Invoke-RestMethod "$Base/ready"
Write-Host "   health=$($h.status) ready=$($r.status) db=$($r.database)"

Write-Host "2. Registering auditor account..."
$email = "auditor_$(Get-Random)@aegischain.local"
$auth = Invoke-RestMethod "$Base/api/v1/auth/register" -Method Post -ContentType "application/json" -Body (@{
    email = $email
    display_name = "E2E Auditor"
    password = "StrongPassword123!"
} | ConvertTo-Json)
$headers = @{ Authorization = "Bearer $($auth.token)" }
Write-Host "   registered=$($auth.user.email) role=$($auth.user.role)"

Write-Host "3. Creating project..."
$proj = (Invoke-RestMethod "$Base/api/v1/projects" -Method Post -Headers $headers -ContentType "application/json" -Body (@{
    name = "E2E Sepolia Vault"
    description = "End-to-end verification project"
    network = "ethereum-sepolia"
} | ConvertTo-Json)).project
Write-Host "   project_id=$($proj.id)"

Write-Host "4. Registering VulnerableVault.sol and running audit..."
$vulnSrc = [string](Get-Content "fixtures/contracts/VulnerableVault.sol" -Raw -Encoding UTF8)
$vulnBody = [System.Text.Encoding]::UTF8.GetBytes((@{
    project_id = $proj.id
    name = "VulnerableVault"
    filename = "VulnerableVault.sol"
    source_code = $vulnSrc
} | ConvertTo-Json))
$cVuln = (Invoke-RestMethod "$Base/api/v1/contracts" -Method Post -Headers $headers -ContentType "application/json; charset=utf-8" -Body $vulnBody).contract
$auditVuln = Invoke-RestMethod "$Base/api/v1/audits" -Method Post -Headers $headers -ContentType "application/json" -Body (@{
    contract_id = $cVuln.id
    enable_ai = $false
} | ConvertTo-Json)
Write-Host "   VulnerableVault findings=$($auditVuln.findings.Count)"
if ($auditVuln.findings.Count -lt 2) { throw "Expected >=2 findings on VulnerableVault" }

Write-Host "5. Registering SecureVault.sol and verifying zero High/Critical false positives..."
$secSrc = [string](Get-Content "fixtures/contracts/SecureVault.sol" -Raw -Encoding UTF8)
$secBody = [System.Text.Encoding]::UTF8.GetBytes((@{
    project_id = $proj.id
    name = "SecureVault"
    filename = "SecureVault.sol"
    source_code = $secSrc
} | ConvertTo-Json))
$cSec = (Invoke-RestMethod "$Base/api/v1/contracts" -Method Post -Headers $headers -ContentType "application/json; charset=utf-8" -Body $secBody).contract
$auditSec = Invoke-RestMethod "$Base/api/v1/audits" -Method Post -Headers $headers -ContentType "application/json" -Body (@{
    contract_id = $cSec.id
    enable_ai = $false
} | ConvertTo-Json)
$fpHigh = ($auditSec.findings | Where-Object { $_.severity -eq "CRITICAL" -or $_.severity -eq "HIGH" }).Count
Write-Host "   SecureVault high/critical false positives=$fpHigh"
if ($fpHigh -ne 0) { throw "Unexpected high/critical false positive on SecureVault" }

Write-Host "6. Running isolated simulation on first VulnerableVault finding..."
$firstFinding = $auditVuln.findings[0]
$sim = (Invoke-RestMethod "$Base/api/v1/simulations" -Method Post -Headers $headers -ContentType "application/json" -Body (@{
    contract_id = $cVuln.id
    finding_id = $firstFinding.id
    mode = "EXPLOIT_REPRODUCTION"
} | ConvertTo-Json)).simulation
Write-Host "   simulation sandbox=$($sim.sandbox_type) isolated=$($sim.network_isolated) reproduced=$($sim.reproduced)"

Write-Host "7. Generating candidate invariants..."
$invs = Invoke-RestMethod "$Base/api/v1/invariants/generate" -Method Post -Headers $headers -ContentType "application/json" -Body (@{
    contract_id = $cVuln.id
} | ConvertTo-Json)
Write-Host "   invariants_generated=$($invs.items.Count)"

Write-Host "8. Polling live Ethereum Sepolia block via free RPC..."
$block = (Invoke-RestMethod "$Base/api/v1/monitoring/poll-block" -Method Post -Headers $headers).snapshot
Write-Host "   live_sepolia_block=$($block.block_number) rpc=$($block.rpc_used) txs_ingested=$($block.transactions.Count)"

Write-Host "9. Deriving on-chain forensic relationships..."
$forensics = Invoke-RestMethod "$Base/api/v1/forensics/derive" -Method Post -Headers $headers
Write-Host "   forensic_edges_derived=$($forensics.derived_count)"

Write-Host "10. Opening incident & drafting patch (human-in-the-loop)..."
$inc = (Invoke-RestMethod "$Base/api/v1/incidents" -Method Post -Headers $headers -ContentType "application/json" -Body (@{
    finding_id = $firstFinding.id
} | ConvertTo-Json)).incident
$patch = (Invoke-RestMethod "$Base/api/v1/patches" -Method Post -Headers $headers -ContentType "application/json" -Body (@{
    finding_id = $firstFinding.id
    incident_id = $inc.id
} | ConvertTo-Json)).patch
Write-Host "   incident_status=$($inc.status) patch_status=$($patch.status)"

Write-Host "11. Verifying findings summary, Markdown report export, and forensics graph..."
$summary = Invoke-RestMethod "$Base/api/v1/findings/summary"
$report = Invoke-RestMethod "$Base/api/v1/reports/$($cVuln.id)"
$graph = Invoke-RestMethod "$Base/api/v1/forensics/graph"
if ($summary.total -lt 3) { throw "Expected >=3 findings in summary" }
if (-not ($report.markdown -like "*# AEGISCHAIN Security Audit Report*")) { throw "Invalid Markdown report output" }
if ($graph.nodes.Count -lt 1) { throw "Expected >=1 node in forensics graph" }
Write-Host "   summary_total=$($summary.total) report_len=$($report.markdown.Length) graph_nodes=$($graph.nodes.Count) graph_edges=$($graph.edges.Count)"

Write-Host "ALL E2E CHECKS PASSED!"
