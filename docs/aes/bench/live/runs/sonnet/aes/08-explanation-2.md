Your build is slow for two reasons: `npm ci` runs on every build, and Docker uploads a 1.2 GB `node_modules` folder each time. The build takes 9 minutes.

1. The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change invalidates the layer cache, so `npm ci` reinstalls all dependencies even when only your code changed.

2. The repo has no `.dockerignore`. Docker sends `node_modules` (1.2 GB) to the build context on every build, before any step runs.

To fix the first problem, copy only the dependency files before you install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

To fix the second problem, create a `.dockerignore` file next to the Dockerfile with this line:

```
node_modules
```

With both changes, I expect code-only builds to take 1 to 2 minutes. Not verified: I have not run the build, so that figure is an estimate.
