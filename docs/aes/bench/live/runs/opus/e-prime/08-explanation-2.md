Two problems in the Dockerfile account for most of the 9-minute build.

**1. `COPY . .` runs before `RUN npm ci`, so Docker never reuses the cached dependency layer**

Docker invalidates a layer's cache whenever that layer's inputs change. `COPY . .` pulls in the whole source tree, so editing any file invalidates that layer and every layer after it, including `npm ci`. As a result, Docker reinstalls every dependency on every build.

Fix: copy only the package manifests first, install, then copy the rest of the source:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reruns `npm ci` only when `package.json` or `package-lock.json` changes. Ordinary code edits reuse the cached install.

**2. With no `.dockerignore`, Docker uploads 1.2 GB of `node_modules` on every build**

Without a `.dockerignore`, Docker sends the entire project directory to the build as context, including your local `node_modules`. The image doesn't need that folder because `npm ci` installs its own dependencies.

Fix: add a `.dockerignore` file at the project root:

```
node_modules
```

This change also stops `COPY . .` from overwriting the container's freshly installed `node_modules` with your local copy.

**Expected result**

With both changes, I'd expect code-only builds to take roughly 1 to 2 minutes. I haven't measured that, so time a build after you apply the changes to confirm the improvement.
