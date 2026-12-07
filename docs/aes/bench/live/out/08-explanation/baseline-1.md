Two causes, both in the Dockerfile:

**1. `COPY . .` comes before `RUN npm ci`.** Any file change invalidates the cache, so `npm ci` reruns on every build. Copy the lockfile first:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` only reruns when dependencies change.

**2. There is no `.dockerignore`.** Docker uploads `node_modules` (1.2 GB) as build context on every build. Add a `.dockerignore`:

```
node_modules
```

**Expected result:** builds that change only code should drop from 9 minutes to about 1–2. That's an estimate; I haven't measured it. Want me to make both changes and time a build?
