USER, ASSISTANT. Subject: Docker build slow.

Build time 9 minutes. Two causes found.

**Cause 1: layer cache invalidated**
Dockerfile runs `COPY . .` before `RUN npm ci`.
Any file change invalidates the cache.
`npm ci` runs on every build.

Fix, in this order:
```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**Cause 2: no .dockerignore**
Docker uploads node_modules, 1.2 GB, as build context on every build.

Fix: create `.dockerignore` containing:
```
node_modules
```

**Expected result**
Code-only builds: 1 to 2 minutes.
This figure is an estimate. NEGATIVE measured.

REQUEST report build time after both changes.

Standing by to apply changes. CONFIRM.
