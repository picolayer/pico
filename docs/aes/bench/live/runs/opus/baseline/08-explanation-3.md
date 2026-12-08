Two problems in the Dockerfile together account for most of the 9-minute build.

**1. `COPY . .` comes before `RUN npm ci`, so the dependency cache never gets reused**

Docker caches each layer and reuses it until something that layer depends on changes. Because the whole project is copied before installing, editing any source file invalidates the cache, and `npm ci` reinstalls every dependency on every build.

The fix is to copy only the manifest files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, `npm ci` only reruns when `package.json` or `package-lock.json` changes. Code-only changes reuse the cached install.

**2. There's no `.dockerignore`, so the 1.2 GB `node_modules` is uploaded every build**

At the start of every build, Docker sends the entire directory to the daemon as build context. That includes your local `node_modules`, which `npm ci` deletes and reinstalls inside the image anyway. Add a `.dockerignore` next to the Dockerfile:

```
node_modules
```

This also stops `COPY . .` from copying your host's `node_modules` into the image.

**Expected result**

With both changes, I'd expect builds where only code changed to take roughly 1–2 minutes. That's an estimate; I haven't measured it. Builds that change dependencies will still run `npm ci` and take longer. Run a build after the changes to see the real numbers.
