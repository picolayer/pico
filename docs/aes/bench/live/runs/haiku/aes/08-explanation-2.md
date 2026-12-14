Your build is slow for two reasons: `npm ci` reruns on every build, and Docker uploads `node_modules` each time. The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change, including a source edit, invalidates the cache at that step, so `npm ci` runs again.

There is also no `.dockerignore`. Docker sends the whole project directory to the builder as the build context, including the 1.2 GB `node_modules`, on every build.

To fix both, make these changes:

1. Create `.dockerignore` in the project root with the line `node_modules`.
2. In the Dockerfile, copy only the manifests before the install: `COPY package.json package-lock.json ./`.
3. Run `RUN npm ci` after that copy.
4. Run `COPY . .` after `npm ci`.

With these changes, I expect a code-only build to take 1 to 2 minutes instead of 9. Not verified: I have not run a build. To measure it, run `time docker build .` once, change a source file, and run it again.
