Your build is slow for two reasons, and both are easy to fix.

**1. The dependency install runs on every build.** The Dockerfile copies the whole project with `COPY . .` before `RUN npm ci`. Any file change, even a one-line edit, invalidates the cache at that step, so Docker reinstalls every dependency each time. Copy the manifests first so the install layer is reused until dependencies change:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**2. Your local `node_modules` is sent as build context.** There's no `.dockerignore`, so Docker uploads the whole directory, including the roughly 1.2 GB in `node_modules`, before the build starts. Add a `.dockerignore` next to the Dockerfile:

```
node_modules
```

You might also add `.git`, `dist`, and any local logs or env files you don't want in the image.

With both changes, code-only rebuilds should drop from about 9 minutes to roughly 1 to 2 minutes. I haven't measured that, so treat it as an estimate. The first build after the change will still be slow because nothing is cached yet. To check the result, make a small code edit, rebuild, and time it.
