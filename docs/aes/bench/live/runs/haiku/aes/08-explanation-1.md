The main cause is that `COPY . .` runs before `RUN npm ci`, so any file change invalidates the cache and forces a full npm install on every build. A second cause is that there is no `.dockerignore`, so Docker sends `node_modules` (1.2 GB) as build context on every build.

Change the Dockerfile to copy only the dependency files first, run `npm ci`, and then copy the rest:

1. Replace `COPY . .` above `RUN npm ci` with `COPY package.json package-lock.json ./`.
2. Keep `RUN npm ci` on the next line.
3. Add `COPY . .` after `RUN npm ci`.

Then create a `.dockerignore` file in the project root containing `node_modules`. This stops the 1.2 GB upload on every build.

With both changes, I expect code-only builds to take 1 to 2 minutes instead of 9. Not verified: I have not run a build to measure this.
