Build slowful for two reasons. Build takes 9 minutes.

**Reason 1: cache kill.** Dockerfile has `COPY . .` before `RUN npm ci`. Any file change kills the layer cache. Npm ci runs every build.

Fix: order the lines thus:
```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**Reason 2: no .dockerignore.** Docker uploads node_modules (1.2 GB) as build context every build.

Fix: add `.dockerignore` with this line:
```
node_modules
```

With both fixes, code-only builds go 1 to 2 minutes. Unmeasured. Run a build and measure.
