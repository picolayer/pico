Your build takes 9 minutes. Your Dockerfile has two problems that cause most of this time.

## 1. Docker runs `npm ci` on each build

The Dockerfile runs `COPY . .` before `RUN npm ci`. When you change a file, the cache for the `COPY` layer is not valid. Docker then runs `npm ci` again, even if your dependencies did not change.

To correct this problem, change the order of the steps:

1. Copy only `package.json` and `package-lock.json`.
2. Run `npm ci`.
3. Copy all other files.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Docker will now run `npm ci` only when `package.json` or `package-lock.json` changes.

## 2. Docker sends `node_modules` on each build

Your project has no `.dockerignore` file. On each build, Docker sends the full directory as the build context. This directory includes `node_modules`, which is 1.2 GB.

To correct this problem, make a `.dockerignore` file in the same directory as the Dockerfile. Put this line in the file:

```
node_modules
```

## Result

I estimate that a build will take 1 to 2 minutes after you change only the code. I did not measure this time. Run the build after you make the two changes to get the real time.

When you change your dependencies, Docker will run `npm ci` again. These builds will take more time.
