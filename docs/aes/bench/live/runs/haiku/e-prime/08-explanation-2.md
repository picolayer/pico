Your build spends most of its 9 minutes on two problems, and both come from the Dockerfile.

**1. Dependencies reinstall on every build.** The Dockerfile runs `COPY . .` before `RUN npm ci`. Docker reuses a cached layer only when its inputs match. Any source file change invalidates the `COPY . .` layer and every layer after it, so `npm ci` downloads and installs all packages again, even when `package.json` and the lockfile have not changed.

Copy only the manifest files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

**2. Docker uploads node_modules as build context.** The project has no `.dockerignore`, so every build sends the entire project directory, including your local `node_modules` (about 1.2 GB), to the Docker daemon. Add a `.dockerignore` file:

```
node_modules
```

You can also list other directories that the image does not need, such as `.git` and build output.

With both changes, builds that change only source code should finish in roughly 1 to 2 minutes. I have not measured this, so treat that figure as an estimate. To check the result, run `time docker build .` before and after the change.
