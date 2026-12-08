It will take about 5 minutes. Do these steps in order:

1. Make a new token:
   ```
   acme tokens create --env staging --name webhook
   ```

2. Put the new token in the store. Put its value in place of `<new-token>`:
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook so that it gets the new token:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. Do a check on the webhook:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   It must give back 200.

5. Take away the old token. Put its id in place of `<old-id>`:
   ```
   acme tokens revoke <old-id>
   ```

**Note:** Do step 5 only after step 4 gives 200. If you take away the old token too soon, the webhook will go down.
