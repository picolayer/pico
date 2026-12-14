Your build takes 9 minutes because of two problems.

## Problem 1: Docker runs `npm ci` on every build

The Dockerfile runs `COPY . .` before `RUN npm ci`. When any file changes, the layer cache is not valid. Docker then runs `npm ci` again.

To fix this problem, change the order of the commands:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker runs `npm ci` again only when a package file changes.

## Problem 2: Docker uploads `node_modules` on every build

Your project has no `.dockerignore` file. Docker uploads `node_modules` (1.2 GB) as build context on every build.

1. Make a file named `.dockerignore` in the same folder as the Dockerfile.
2. Add this line to the file: `node_modules`

## Expected result

I think a build with only code changes will take 1 to 2 minutes after both changes. I did not measure this time, so it is an estimate.
