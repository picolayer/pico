Your build is slow for two main reasons. Both are easy to fix.

## Why it is slow

**1. Dependencies install on every build.**
Your Dockerfile copies all your files before it runs `npm ci`. Docker reuses saved steps only when their inputs have not changed. Any code change counts as a change, so Docker runs `npm ci` again every time. That step is usually the slowest part of the build.

**2. Your `node_modules` folder goes to Docker every time.**
You have no `.dockerignore` file. Docker sends your whole project folder to the build, including `node_modules` (1.2 GB). This upload happens before the build starts, on every run.

## How to fix it

**Step 1: Add a `.dockerignore` file.**
Create this file next to your Dockerfile:

```
node_modules
```

This stops Docker from sending `node_modules` with the build.

**Step 2: Copy the package files first.**
Change the order of the steps in your Dockerfile:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs only when `package.json` or `package-lock.json` changes. Code changes skip that step.

## What to expect

I expect code-only builds to take 1 to 2 minutes instead of 9. I have not measured this. Run `time docker build .` before and after the changes to check the result.
