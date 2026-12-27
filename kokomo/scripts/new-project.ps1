<#
.SYNOPSIS
  Legt ein neues Projekt für den DDD Discovery Workflow an.

.DESCRIPTION
  - kopiert project-template/ nach <ProjectsRoot>/<Name>
  - ersetzt Platzhalter (Projektname, Workflow-Version, Datum)
  - legt die Ordner der Knowledge DB an
  - verlinkt workflow/skills per Junction nach <projekt>/.claude/skills
  - erlaubt dem Projekt Zugriff auf das Workflow-Repo (additionalDirectories),
    damit Workflow-Änderungen auf ausdrückliche Anweisung möglich sind

.EXAMPLE
  .\new-project.ps1 -Name beispielprojekt
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidatePattern('^[A-Za-z0-9][A-Za-z0-9._-]*$')]
    [string]$Name,

    [string]$ProjectsRoot
)

$ErrorActionPreference = 'Stop'

$workflowRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if (-not $ProjectsRoot) {
    $ProjectsRoot = Join-Path (Split-Path $workflowRoot -Parent) 'projects'
}
if (-not (Test-Path $ProjectsRoot)) {
    New-Item -ItemType Directory -Path $ProjectsRoot | Out-Null
}

$target = Join-Path $ProjectsRoot $Name
if (Test-Path $target) {
    throw "Projektordner existiert bereits: $target"
}

$template = Join-Path $workflowRoot 'project-template'
$skills = Join-Path $workflowRoot 'skills'
$version = (Get-Content (Join-Path $workflowRoot 'VERSION') -Raw).Trim()
$date = Get-Date -Format 'yyyy-MM-dd'

# 1. Vorlage kopieren
Copy-Item -Path $template -Destination $target -Recurse

# 2. Platzhalter ersetzen
$claudeMd = Join-Path $target 'CLAUDE.md'
$content = Get-Content $claudeMd -Raw -Encoding UTF8
$content = $content.Replace('{{PROJECT_NAME}}', $Name).Replace('{{WORKFLOW_VERSION}}', $version).Replace('{{DATE}}', $date)
[System.IO.File]::WriteAllText($claudeMd, $content, (New-Object System.Text.UTF8Encoding($false)))

# 3. Knowledge-DB-Gerüst (Record-Sammlungen des gemeinsamen Vaults)
$knowledgeDirs = 'vision', 'eventstorming', 'personas', 'actors', 'terms', 'bounded-contexts', 'subdomains', 'aggregates', 'context-relationships', 'interfaces', 'processes', 'commands', 'policies', 'events', 'read-models', 'rules', 'goals', 'milestones', 'epics', 'stories', 'acceptance-criteria', 'questions', 'decisions', 'evidence', 'usecases', 'changes', 'feedback'
foreach ($dir in $knowledgeDirs) {
    $path = Join-Path (Join-Path $target 'knowledge') $dir
    New-Item -ItemType Directory -Path $path -Force | Out-Null
    New-Item -ItemType File -Path (Join-Path $path '.gitkeep') -Force | Out-Null
}
$statePath = Join-Path (Join-Path $target 'kokomo') 'state'
New-Item -ItemType Directory -Path $statePath -Force | Out-Null
New-Item -ItemType File -Path (Join-Path $statePath '.gitkeep') -Force | Out-Null

# 4. Skills per Junction einbinden
$claudeDir = Join-Path $target '.claude'
New-Item -ItemType Directory -Path $claudeDir -Force | Out-Null
New-Item -ItemType Junction -Path (Join-Path $claudeDir 'skills') -Target $skills | Out-Null

# 5. Zugriff auf das Workflow-Repo erlauben
$settings = @{ permissions = @{ additionalDirectories = @($workflowRoot) } } | ConvertTo-Json -Depth 5
[System.IO.File]::WriteAllText((Join-Path $claudeDir 'settings.json'), $settings, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "Projekt angelegt: $target"
Write-Host "Workflow-Version: $version"
Write-Host "Skills (Junction): $claudeDir\skills -> $skills"
Write-Host "Nächster Schritt: Session in '$target' starten."
