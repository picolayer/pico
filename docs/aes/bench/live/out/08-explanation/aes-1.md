Your 9-minute build has two causes: `npm ci` runs on every build, and Docker uploads 1.2 GB of `node_modules` each time.

The first cause is the order of steps in the Dockerfile. `COPY . .` runs before `RUN npm ci`, so any file change invalidates the layer cache, and `npm ci` runs again. Copy the package files first, install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reuses the cached `npm ci` layer unless `package.json` or `package-lock.json` changes.

The second cause is the missing `.dockerignore` file. Without it, Docker sends your local `node_modules` (1.2 GB) as build context on every build. Add a `.dockerignore` at the repo root with this line:

```
node_modules
```

With both changes, I expect builds that change only code to take 1 to 2 minutes. Not verified: I have not run a build to measure this.
