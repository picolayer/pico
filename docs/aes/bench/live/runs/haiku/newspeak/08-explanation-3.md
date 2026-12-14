**Why build slow: two cause.**

1. **Dockerfile copy all code before install.** `COPY . .` come before `RUN npm ci`. Any file change break cache at that layer. So `npm ci` run again every build. Install is slowest step, and it run every time.

2. **No `.dockerignore`.** Docker send whole folder to builder as context, including `node_modules` (1.2 GB). This upload happen every build, even when nothing change.

**Fix:**

Change Dockerfile so dependency files copy first:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Add `.dockerignore` file in project root:

```
node_modules
```

**Expected result:** code-only build take 1 to 2 minute, down from 9. This is estimate. I have not measured it. Run `time docker build .` before and after to confirm.
