The build is slow for two reasons.

**Reason 1: The Dockerfile copies all files too early.**
The Dockerfile runs `COPY . .` before `RUN npm ci`. Docker reuses a layer only when its input does not change. Any file change makes the COPY layer change. Then Docker runs `npm ci` again on every build.

**Reason 2: The project has no .dockerignore file.**
Docker sends the whole project folder to the build daemon. This set of files is the build context. The `node_modules` folder is 1.2 GB, so Docker sends it on every build.

**Fix 1: Add a .dockerignore file.**
Create a file named `.dockerignore` in the project root folder. Add this line to the file:

```
node_modules
```

**Fix 2: Copy the package files before the rest of the code.**
Do not remove the `package-lock.json` file. Without it, `npm ci` fails.

Replace the `COPY . .` line in the Dockerfile with these lines:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs again only when the package files change. The first build after these changes is still slow because Docker must fill the cache.

With both fixes, a build that changes only code should take 1 to 2 minutes. This is an estimate, and we have not measured it yet. Run `time docker build -t myapp .` to measure the new build time.
