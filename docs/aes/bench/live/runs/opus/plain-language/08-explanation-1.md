Your build is slow for two reasons. Both are in the Dockerfile and both are quick to fix.

## 1. Every build reinstalls all your packages

Your Dockerfile runs `COPY . .` before `RUN npm ci`. Docker reuses a saved step (a cached layer) only if nothing that step depends on has changed. Because `COPY . .` copies every file, any code change makes Docker throw away the cache. Then `npm ci` runs from scratch on every build.

**Fix:** Copy only the package files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs only when `package.json` or `package-lock.json` changes. A code-only change reuses the cached install.

## 2. Docker uploads 1.2 GB of files it doesn't need

You have no `.dockerignore` file. So at the start of every build, Docker sends your whole folder to the build engine, including `node_modules` (1.2 GB). The build never uses that copy, because `npm ci` installs fresh packages inside the image.

**Fix:** Create a `.dockerignore` file next to your Dockerfile with this line:

```
node_modules
```

## What to expect

Your build takes 9 minutes now. With both fixes, I expect builds after a code-only change to take 1 to 2 minutes. That is an estimate. I have not measured it. Builds that change your packages will still run `npm ci` and take longer.

To check, run the build twice. The first build fills the cache. Then change one source file and time the second build.
