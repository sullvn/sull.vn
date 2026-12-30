---
name: web-style
description: Web platform standards, such as HTML, accessibility and browser support, to apply when writing or reviewing anything that runs in the browser. Builds on `code-quality`.
---

Apply `code-quality` first. These rules add to it for the web platform.

## Best Practices

Before building or changing a UI pattern, look it up in Modern Web Guidance. Its instructions are in `node_modules/modern-web-guidance/skills/modern-web-guidance/SKILL.md`, from the repo's root.

Where they say to run `npx -y modern-web-guidance@latest` or `pnpx modern-web-guidance@latest`, run `pnpm exec modern-web-guidance` instead. The others download the newest release, rather than the version this repo pins.

Treat its guides as reference. Where they conflict with this repo's skills or existing code, the repo wins.
