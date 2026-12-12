# Security

Please report vulnerabilities privately through GitHub: **Security → Report a vulnerability**. Do not open a public issue.

Include the version, the operating system and steps to reproduce. Never include real notes, keys or financial data.

## Known limit
The tray passes a single-use, 60 second login ticket to the browser on its command line. On a computer shared with other users, one of them could read it from the process list and use it before your browser does. You would then see the "open the link" message; delete `80_System/.key`, restart, and report it.

What the program does and does not protect against is described in section 8 of the guide.
