The 9-minute build has two causes: the Dockerfile reinstalls every dependency on each build, and Docker uploads 1.2 GB of `node_modules` before the build even starts.

The first cause is the order of steps. The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change then invalidates the layer cache, so `npm ci` runs every time. Copy the package files first, install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reuses the `npm ci` layer until `package.json` or `package-lock.json` changes.

The second cause is the missing `.dockerignore` file. Without it, Docker sends your local `node_modules` (1.2 GB) as build context on every build. Add a `.dockerignore` at the repo root with this line:

```
node_modules
```

With both changes, I expect code-only builds to take 1 to 2 minutes. Not verified: I have not run or timed the build.
