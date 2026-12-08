Build ninemins. Two causes.

**Cause one: COPY order ungood.** `COPY . .` comes before `RUN npm ci`. Any filechange unvalids layercache. npm ci runs every build.

Fix:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now npm ci reruns only when package files change.

**Cause two: no .dockerignore.** Docker uploads node_modules (1.2 GB) as buildcontext every build.

Fix: make `.dockerignore`:

```
node_modules
```

**Result:** Both fixes make codeonly builds onetwo mins. Unmeasured. Measure after change.
