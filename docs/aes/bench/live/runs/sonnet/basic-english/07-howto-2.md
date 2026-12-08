The work takes about 5 minutes. Do these steps in order.

1. Make a new token:
   ```
   acme tokens create --env staging --name webhook
   ```

2. Put the new token in the store:
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Do a restart, so the webhook will take the new token:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. See that all is well:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   It must give back 200.

5. Take away the old token:
   ```
   acme tokens revoke <old-id>
   ```
   Do this only after step 4 is good. If you do it before, the webhook will have no working token.
