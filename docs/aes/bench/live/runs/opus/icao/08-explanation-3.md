**TEAM, CLAUDE, DOCKER BUILD SLOW. CURRENT BUILD TIME 9 MINUTES. 2 CAUSES.**

**1. Cache invalidation.**
`COPY . .` runs before `RUN npm ci`. Any file change invalidates the cache, so `npm ci` runs on every build.
Fix: copy the manifests first, install, then copy the source.
```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**2. Build context size.**
There is no `.dockerignore`, so Docker uploads `node_modules` (1.2 GB) as build context on every build.
Fix: create a `.dockerignore` file with this line:
```
node_modules
```

**3. Expected result.**
With both fixes, code-only builds should take 1 to 2 minutes. This is an estimate. NOT MEASURED.

REQUEST: apply both fixes, run 1 code-only build, then REPORT the build time.
