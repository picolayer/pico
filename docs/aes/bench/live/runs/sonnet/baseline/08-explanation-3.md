Two things in your Dockerfile are causing the slowness.

**1. Layer cache is invalidated on every build**

`COPY . .` comes before `RUN npm ci`. Any file change, even a one-line edit to source code, invalidates that layer and everything after it, so `npm ci` reinstalls all dependencies every time.

Fix: copy only the dependency manifests first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` only reruns when `package.json` or `package-lock.json` change.

**2. No `.dockerignore`, so `node_modules` is sent as build context**

Without a `.dockerignore`, Docker uploads your local `node_modules` (1.2 GB) to the daemon on every build, before any step runs.

Fix: add a `.dockerignore` file in the project root containing at least:

```
node_modules
```

It's also worth adding things like `.git` and any build output directories, since they don't need to be in the context either.

**Expected result**

Your build currently takes 9 minutes. With both changes, I'd expect code-only builds to drop to roughly 1 to 2 minutes. That's an estimate, not something I've measured, so the actual number may differ. Builds that change dependencies will still pay the full `npm ci` cost.

Want me to make these edits?
