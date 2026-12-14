Two problems are likely making your build take 9 minutes:

1. **Dependencies reinstall on every build.** The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change, even a one-line edit, invalidates the cache at the COPY step, so Docker reruns `npm ci` from scratch every time. Copy only the manifest files first, so the install layer stays cached until dependencies change:

   ```dockerfile
   COPY package.json package-lock.json ./
   RUN npm ci
   COPY . .
   ```

2. **Your local `node_modules` is sent to Docker on every build.** You have no `.dockerignore`, so the build context includes the 1.2 GB `node_modules` folder on your machine. Docker uploads that before the build starts. Add a `.dockerignore` file next to the Dockerfile:

   ```
   node_modules
   ```

   You can also add `.git` and any build output directories (like `dist`) if you have them.

With both changes, a build after a code-only change should skip the `npm ci` step and avoid the large upload, so I'd expect it to finish in roughly 1 to 2 minutes. I haven't measured this, so check the time on your next build. A first build after changing `package.json` or the lockfile will still run `npm ci` and take close to the full time.
