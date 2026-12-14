Your build is slow for two reasons. The Dockerfile order causes the first reason, and the missing `.dockerignore` file causes the second.

**Reason 1: Dockerfile order.** The Dockerfile copies all project files before it runs `npm ci`. Docker treats any file change as a new layer. Therefore, Docker runs `npm ci` again on every build, even when the dependencies do not change.

To fix the order, make these changes in the Dockerfile:

> Make sure that `package-lock.json` is in the project folder. If it is not, `npm ci` fails.

1. Delete the line `COPY . .` above `RUN npm ci`.
2. Add `COPY package.json package-lock.json ./` above `RUN npm ci`.
3. Add `COPY . .` below `RUN npm ci`.

**Reason 2: No `.dockerignore` file.** Docker sends the build context to the builder on every build. The `node_modules` folder is 1.2 GB, so Docker sends it every time. A `.dockerignore` file stops this transfer.

To fix the build context:

1. Create a file named `.dockerignore` in the project folder.
2. Add this line to the file: `node_modules`

After these changes, Docker runs `npm ci` only when `package.json` or `package-lock.json` changes. I expect a build that changes only code to take 1 to 2 minutes. I have not measured this time. Run the build again and measure the time to confirm the result.
