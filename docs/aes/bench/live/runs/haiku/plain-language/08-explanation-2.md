The build is slow for two main reasons. Both are easy to fix.

## Why it's slow

1. **Dependencies reinstall on every build.** Your Dockerfile copies all project files before it runs `npm ci` (which installs packages from your lock file). Docker saves each step as a cached layer. When any file changes, Docker must rebuild that layer and every layer after it. So a one-line code change forces a full dependency install.

2. **Docker uploads `node_modules` every time.** Docker sends your project folder to the build as the "build context." You have no `.dockerignore` file, so Docker includes `node_modules` (about 1.2 GB). It uploads that folder on every build, even though the image installs its own copy.

## How to fix it

**Step 1: Copy the package files first, then install.**

Change the Dockerfile to this order:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker reruns `npm ci` only when `package.json` or `package-lock.json` changes.

**Step 2: Create a `.dockerignore` file.**

Add this file in the same folder as your Dockerfile:

```
node_modules
```

Docker now skips the 1.2 GB folder when it builds the context.

## What to expect

With both changes, I expect builds that change only code to take 1 to 2 minutes. I have not measured this. The first build after the change still takes the full time, because Docker has no cache yet.

To check the result, run the build twice. Change one source file between runs, then compare the times.
