USER, ASSISTANT. Subject: Docker build duration, 9 minutes.

Two causes found in Dockerfile.

**Cause 1: layer cache invalidated.**
`COPY . .` is before `RUN npm ci`.
Any file change invalidates the cache. `npm ci` runs on every build.

REQUEST change order:
1. `COPY package.json package-lock.json ./`
2. `RUN npm ci`
3. `COPY . .`

**Cause 2: no .dockerignore.**
Docker uploads node_modules, 1.2 GB, as build context on every build.

REQUEST add file `.dockerignore` containing `node_modules`.

**Expected result:** code-only builds 1 to 2 minutes.
NEGATIVE measured. Estimate only.

REPORT build time after both changes.
