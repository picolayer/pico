Two things in your Dockerfile are causing the slowness.

**1. Layer cache is invalidated on every build**

You run `COPY . .` before `RUN npm ci`. Any file change, even a one-line edit to source code, invalidates that layer and everything after it, so `npm ci` reinstalls all dependencies every time.

Fix: copy only the dependency manifests first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` only reruns when `package.json` or `package-lock.json` changes.

**2. No `.dockerignore`, so `node_modules` is uploaded as build context**

Without a `.dockerignore`, Docker sends your local `node_modules` (about 1.2 GB) to the daemon on every build, before any step runs.

Fix: add a `.dockerignore` file next to the Dockerfile containing at least:

```
node_modules
```

You may also want to add `.git` and any build output directories, since they add to the context too.

**Expected result**

The build currently takes 9 minutes. With both changes, I'd expect code-only builds to drop to roughly 1 to 2 minutes. That's an estimate, not something I've measured, so check it against your actual build times. Builds that change dependencies will still pay for a full `npm ci`.

I can make both changes for you if you'd like.
