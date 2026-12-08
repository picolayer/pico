# Why your Docker build is slow

Your Docker build takes 9 minutes because of two problems in the Dockerfile.

## Problem 1: Docker does not use the layer cache for `npm ci`

The Dockerfile runs `COPY . .` before `RUN npm ci`. When you change a file, Docker cannot use the cached layer. Thus, `npm ci` runs again on each build.

To correct this problem, change the order of the instructions:

1. Copy `package.json` and `package-lock.json`.
2. Run `npm ci`.
3. Copy the other files.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Docker will then run `npm ci` only when `package.json` or `package-lock.json` changes.

## Problem 2: Docker sends `node_modules` on each build

The project has no `.dockerignore` file. Thus, Docker sends the `node_modules` directory (1.2 GB) as build context on each build.

To correct this problem, do these steps:

1. Make a file with the name `.dockerignore` in the same directory as the Dockerfile.
2. Add this line to the file:

```
node_modules
```

## Result

After the two changes, a build with only code changes will possibly take 1 to 2 minutes. I did not measure this time. It is only an estimate. Measure the build time after you make the changes.
