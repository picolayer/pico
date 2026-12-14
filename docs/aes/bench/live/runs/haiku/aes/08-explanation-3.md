The main cause is `COPY . .` running before `RUN npm ci`: any source file change invalidates the cache, so `npm ci` reinstalls every dependency on every build. A second cause is the missing `.dockerignore`, which sends the 1.2 GB `node_modules` folder as build context each time.

Fix the Dockerfile order first. Copy only the manifests, install, then copy the rest:
1. Change the copy to `COPY package.json package-lock.json ./`.
2. Keep `RUN npm ci` directly after it.
3. Move `COPY . .` below `RUN npm ci`.

Then add a `.dockerignore` file in the same directory as the Dockerfile, containing the line `node_modules`.

Based on these two changes, I expect a build that changes only source code to take 1 to 2 minutes instead of 9. Not verified: I have not run a build, so measure the time after the change.
