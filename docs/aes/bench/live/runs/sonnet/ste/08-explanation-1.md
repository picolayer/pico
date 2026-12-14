Your build takes 9 minutes because of two problems in the Dockerfile.

**Problem 1: The layer cache is not used**

The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change makes the layer cache invalid. Then `npm ci` runs again on every build.

**Problem 2: The build context is too large**

The project has no `.dockerignore` file. Docker sends the `node_modules` directory (1.2 GB) as build context on every build.

**Fix 1: Change the order of the commands**

Replace the line `COPY . .` and the line `RUN npm ci` with these three lines:

```
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Docker now runs `npm ci` again only when a package file changes.

**Fix 2: Add a .dockerignore file**

Create a file named `.dockerignore` in the same directory as the Dockerfile. Put this line in the file:

```
node_modules
```

**Expected result**

With both changes, I expect a code-only build to take 1 to 2 minutes. I did not measure this time. Run a build after the changes to check it.
