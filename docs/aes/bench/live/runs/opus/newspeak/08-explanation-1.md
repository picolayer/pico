Build ungood: 9 minutes. Two causes.

**Cause one: cacheorder ungood.**
Dockerfile makes `COPY . .` before `RUN npm ci`. Any filechange unvalids layercache. npm ci runs every build.

Fix: copy packagefiles first, then npm ci, then all code.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now npm ci runs only when packagefiles change.

**Cause two: no .dockerignore.**
Docker uploads node_modules (1.2 GB) as buildcontext every build.

Fix: make `.dockerignore`:

```
node_modules
```

**Result:** with both fixes, codeonly builds expected 1 to 2 minutes. This number is unmeasured. Measure after change.
