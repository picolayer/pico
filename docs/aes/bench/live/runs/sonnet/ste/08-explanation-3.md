Your build takes 9 minutes because of two problems.

## Problem 1: The layer cache does not work

The Dockerfile runs `COPY . .` before `RUN npm ci`. When any file changes, Docker invalidates the layer cache. Then `npm ci` runs again on every build.

Change the Dockerfile to use this order:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker runs `npm ci` again only when `package.json` or `package-lock.json` changes.

## Problem 2: The build context is too large

You have no `.dockerignore` file. Docker uploads `node_modules` (1.2 GB) as build context on every build.

Create a `.dockerignore` file in the project root. Add this line to the file:

```
node_modules
```

## Expected result

I think code-only builds will take 1 to 2 minutes after both changes. I did not measure this time. Make the changes, then run a build after a code-only change to confirm the time.
