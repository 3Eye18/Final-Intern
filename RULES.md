## Agent Rules
- Prefer editing existing files over creating new ones
- Always run the linter after making changes
- Ask before deleting files or making breaking changes
- When unsure about scope, do less and confirm
- Load external rule files only when relevant to the task

## Security — NEVER DO
- Never log secrets, tokens, or passwords
- Never hardcode credentials or API keys
- Never commit `.env` files
- Never disable SSL verification
- Secrets go in environment variables only