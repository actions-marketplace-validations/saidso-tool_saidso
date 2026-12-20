@echo off
rem saidso's hook for the Claude Code plugin on Windows, where Claude Code runs hooks in PowerShell when Git
rem Bash isn't installed. The command in hooks.json runs `./saidso-hook`: sh and Git Bash run the script of that
rem name, and PowerShell runs this file. Both do the same, so keep them in step:
rem
rem If saidso's hooks are already in Claude Code settings (from `saidso install`), it does nothing, so each event is
rem checked once. Otherwise it passes the event on stdin to the saidso binary (%SAIDSO_BIN%, else
rem %USERPROFILE%\.saidso\bin\saidso.exe, else `saidso` on PATH). With no binary it tells the user how to install
rem one at session start.
rem
rem Usage (from hooks.json): saidso-hook.cmd <EVENT>

setlocal
set "event=%~1"

rem A settings install's hook command is a path ending in \saidso.exe or /saidso, which the plugin's own entries
rem ("saidso@saidso") never match.
for %%F in ("%USERPROFILE%\.claude\settings.json" "%CLAUDE_PROJECT_DIR%\.claude\settings.json" "%CLAUDE_PROJECT_DIR%\.claude\settings.local.json" "%ProgramFiles%\ClaudeCode\managed-settings.json") do (
    if exist "%%~F" findstr /R /C:"[/\\]saidso\.exe\"" /C:"[/\\]saidso\"" "%%~F" >nul 2>&1 && goto skip
)

set "bin=%SAIDSO_BIN%"
if not defined bin if exist "%USERPROFILE%\.saidso\bin\saidso.exe" set "bin=%USERPROFILE%\.saidso\bin\saidso.exe"
if not defined bin for /f "delims=" %%B in ('where saidso 2^>nul') do if not defined bin set "bin=%%B"
if defined bin goto run

if /i not "%event%"=="SessionStart" goto skip
more >nul 2>&1
echo {"systemMessage": "saidso plugin: the saidso program isn't installed, so this session is not being checked. Install it without settings hooks (the plugin runs them), then start a new session. macOS/Linux: curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh ^| sh -s -- --no-hooks   Windows (PowerShell): $env:SAIDSO_INSTALL_ARGS = '--no-hooks'; irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 ^| iex"}
exit /b 0

:run
rem hooks.json changed into the plugin's scripts folder; go back to the project like a hook without the plugin.
if defined CLAUDE_PROJECT_DIR cd /d "%CLAUDE_PROJECT_DIR%" 2>nul
rem `call` so that a SAIDSO_BIN that is itself a .cmd returns here with its exit code.
call "%bin%" hook
exit /b %errorlevel%

rem Read and drop the event, then exit 0: Claude Code goes on as if no hook ran.
:skip
more >nul 2>&1
exit /b 0
