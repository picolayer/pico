Your build is slow for two reasons.

**Reason 1: The cache is not used for the dependencies.**

The Dockerfile copies all files before it runs `npm ci`. When one file changes, Docker does not use the cache for the `COPY` layer. The layers after it run again, so `npm ci` runs on every build.

**Reason 2: The build context is too large.**

There is no `.dockerignore` file. Docker sends `node_modules` (1.2 GB) to the build context on every build.

**How to fix it**

1. Create a file named `.dockerignore` in the project root.
2. Add this line to the `.dockerignore` file: `node_modules`
3. Open the Dockerfile.
4. Put `COPY package.json package-lock.json ./` before `RUN npm ci`.
5. Put `COPY . .` after `RUN npm ci`.
6. Run the `docker build` command again. Note the time.

With these changes, a build that changes only code should take 1 to 2 minutes. We have not measured this. Step 6 shows the actual time.
