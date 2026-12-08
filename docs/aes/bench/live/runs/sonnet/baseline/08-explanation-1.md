Two things in your Dockerfile are causing the slowness.

**1. Dependency install runs on every build.**
Your Dockerfile does `COPY . .` before `RUN npm ci`. Any change to any file invalidates that layer's cache, so `npm ci` reruns from scratch every time, even for a one-line code edit. Copy only the dependency manifests first, install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now the `npm ci` layer is only rebuilt when `package.json` or `package-lock.json` changes.

**2. There's no `.dockerignore`, so you upload `node_modules` every build.**
Without one, Docker sends your whole directory as build context, including the 1.2 GB `node_modules`. Add a `.dockerignore` with at least:

```
node_modules
```

(You'll probably want `.git` and any build output directories in there too.)

**Expected impact:** The build currently takes 9 minutes. With both changes, I'd expect code-only builds to land around 1 to 2 minutes, but that's an estimate, not something I've measured. Builds that change dependencies will still pay the full `npm ci` cost.

If you make the changes and want to check the result, run the build twice (once to warm the cache, once after touching a source file) and compare timings.
