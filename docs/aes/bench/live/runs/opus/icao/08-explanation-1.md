TEAM, ASSISTANT, DOCKER BUILD SLOW. CAUSE: 2 ITEMS.

1. CACHE MISS ON NPM CI
`COPY . .` runs before `RUN npm ci`. Any file change invalidates the cache, so `npm ci` runs on every build.
FIX: change the order:
```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

2. BUILD CONTEXT 1.2 GB
There is no `.dockerignore`. Docker uploads `node_modules` (1.2 GB) on every build.
FIX: add `.dockerignore`:
```
node_modules
```

3. EXPECTED RESULT
Current build time: 9 minutes.
Estimated build time after both fixes, for code-only changes: 1 to 2 minutes. NOT MEASURED.
REQUEST you apply both fixes and report the build time.
