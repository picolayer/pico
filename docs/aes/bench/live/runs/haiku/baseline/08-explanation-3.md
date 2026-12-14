Your build is slow for two reasons, and both are easy to fix.

**1. The dependency install reruns on every build.** Your Dockerfile copies the whole project with `COPY . .` before `RUN npm ci`. Docker caches each layer and reuses it only if its inputs haven't changed. Any source file change invalidates the `COPY . .` layer, so `npm ci` runs again from scratch. Copy only the manifest files first:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` reruns only when `package.json` or `package-lock.json` changes. Code-only changes reuse the cached install.

**2. Docker sends `node_modules` as build context.** There's no `.dockerignore`, so every build uploads your local `node_modules` (about 1.2 GB) to the daemon before it starts. Create a `.dockerignore` in the project root:

```
node_modules
```

You may also want to add `.git`, `dist`, and `*.log` if they're present.

With both changes, I'd expect code-only rebuilds to drop to roughly 1 to 2 minutes. I haven't measured that, though, so treat it as an estimate. The first build after the change will still be slow because nothing is cached yet. Subsequent builds should be fast.
