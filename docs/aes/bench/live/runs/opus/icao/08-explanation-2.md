**TEAM, ASSISTANT, DOCKER BUILD TIME 9 MINUTES, TWO CAUSES**

**1. LAYER CACHE BROKEN**
`COPY . .` runs before `RUN npm ci`.
Any file change invalidates the cache.
`npm ci` runs on every build.
FIX: copy lockfiles first, install, then copy source.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**2. NO .dockerignore**
Docker uploads `node_modules` (1.2 GB) as build context on every build.
FIX: add `.dockerignore` in the build context root.

```
node_modules
```

**3. EXPECTED RESULT**
Code-only builds: 1 to 2 minutes with both fixes.
This is an estimate. I have NOT measured it.
REQUEST: report build time after the change.
