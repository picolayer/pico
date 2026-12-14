Two problems combine to make your build take 9 minutes.

**1. `COPY . .` runs before `RUN npm ci`.** Docker reuses a cached layer only when its inputs match. The `COPY . .` layer includes every source file, so any code edit invalidates it. Docker then reruns every later step, including `npm ci`, and reinstalls all dependencies on each build.

To fix this, copy the manifest files first, install, and then copy the rest of the source:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

The install layer now rebuilds only when the dependencies change.

**2. No `.dockerignore`.** Before the build starts, Docker sends the project directory to the daemon as build context. Your local `node_modules` (about 1.2 GB) goes with it on every build, even though the image installs its own copy. Add a `.dockerignore` file:

```
node_modules
```

You can also exclude other local artifacts, such as `.git`, build output, and logs.

With both changes, I expect code-only builds to take roughly 1 to 2 minutes. I have not measured that. To confirm, edit a source file and run `time docker build .` twice. The first build after the change still runs the full install.
