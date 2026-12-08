Your Docker build takes 9 minutes because of two problems. Each problem has a fix.

## Problem 1: Docker cannot use the layer cache for `npm ci`

The Dockerfile runs `COPY . .` before `RUN npm ci`. When you change a file in the project, Docker cannot use the cached layer for `COPY . .`. Thus, Docker also cannot use the cache for the steps after it. As a result, `npm ci` runs on each build, also when the dependencies do not change.

**Fix:**

1. Open the Dockerfile.
2. Replace the `COPY . .` and `RUN npm ci` lines with these 3 lines:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

After this change, Docker runs `npm ci` only when `package.json` or `package-lock.json` changes.

## Problem 2: Docker sends `node_modules` as build context

The project has no `.dockerignore` file. Thus, at the start of each build, Docker sends the `node_modules` directory (1.2 GB) as build context.

**Fix:**

1. Make a file with the name `.dockerignore` in the root directory of the build context. This is usually the directory that contains the Dockerfile.
2. Add this line to the file:

```
node_modules
```

## Expected result

With the two changes, a build after a change to code only will take approximately 1 to 2 minutes. I did not measure this value. The first build after the changes runs `npm ci` one time. To get the real value, measure the time of the second build.
