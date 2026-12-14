Two problems slow the build, and you can fix both.

**1. The dependency install reruns on every change.** Your Dockerfile copies the whole project with `COPY . .` before `RUN npm ci`. Docker reuses a cached layer only when its inputs match. Any file change, even to a source comment, changes the `COPY . .` layer. Docker then discards the cache for every later step and reruns `npm ci` from scratch.

Copy the manifest files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` reruns only when `package.json` or `package-lock.json` changes.

**2. Docker uploads node_modules as build context.** Without a `.dockerignore` file, Docker sends the entire project directory, including the 1.2 GB `node_modules`, before the build starts. Create a `.dockerignore` file next to your Dockerfile:

```
node_modules
```

Add other local-only paths too, such as `.git` or build output, if you have them.

With both changes, code-only builds should take roughly 1 to 2 minutes. I have not measured this. The first build after the change still runs the full install, so time a second build after a code edit to confirm the improvement.
