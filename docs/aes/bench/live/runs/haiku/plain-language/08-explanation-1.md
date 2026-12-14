The build is slow for two reasons. Each one makes Docker reinstall your packages on every build.

## Problem 1: The cache breaks on every code change

Your Dockerfile copies all files (`COPY . .`) before it runs `npm ci`. Docker caches each step. When a step's inputs change, Docker reruns that step and every step after it. Any file change, even a comment edit, changes the copied files. So `npm ci` runs again each time.

**Fix:** Copy only the package files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Packages now reinstall only when `package.json` or `package-lock.json` changes.

## Problem 2: Docker uploads `node_modules` every time

Docker sends your project folder to the build as the "build context." You have no `.dockerignore` file, so Docker sends `node_modules` too. That folder is 1.2 GB, and it is sent on every build.

**Fix:** Create a file named `.dockerignore` in the project root:

```
node_modules
```

## What to expect

- Builds that change only code should take about 1 to 2 minutes. The 9-minute build should drop sharply.
- I have not measured this yet. The actual time depends on your machine and network.

## How to check

1. Make both changes.
2. Run `time docker build -t myapp .` to build once. This first build is still slow because the cache is empty.
3. Change one source file.
4. Run the same command again. Compare the time with the first build.

If the second build is still slow, send me the build output. I can check which step takes the time.
