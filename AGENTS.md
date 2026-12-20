# Agent instructions

The Picasa Rebirth 2.0 rebuild is in progress on branch `gpui-rebuild`.
Start with `docs/rebuild/HANDOVER.md` (current state and next steps), then `docs/rebuild/BRIEF.md`.

- Build on Windows only from PowerShell after `. "$HOME\msvc\setup_x64.ps1"`. Never run cargo from Git Bash
  (Git's `link.exe` shadows the MSVC linker).
- Never push `main`, merge, tag or publish a release without the owner's OK.
- Never copy Google's Picasa logo or other Google artwork.
