Your 9-minute build has two causes: Docker cannot cache the `npm ci` step, and it uploads 1.2 GB of `node_modules` as build context on every build.

First, your Dockerfile runs `COPY . .` before `RUN npm ci`. Any change to any file invalidates that layer, so `npm ci` runs again on every build. Copy only the package files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reuses the cached `npm ci` layer unless `package.json` or `package-lock.json` changes.

Second, the project has no `.dockerignore` file, so Docker sends your local `node_modules` (1.2 GB) to the build on every run. Add a `.dockerignore` file at the project root with this line:

```
node_modules
```

With both changes, I estimate that builds with code-only changes will take 1 to 2 minutes. I have not measured this, so please time one build after the change to confirm.
