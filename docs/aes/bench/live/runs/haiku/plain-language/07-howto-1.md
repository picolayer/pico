Rotating the staging webhook token takes about 5 minutes. Do the steps in order. Do not revoke the old token until the health check passes. If you revoke it early, the webhook stops working.

Before you start, write down the ID of the current token. You need it in step 5.

## Steps

1. **Create a new token.**

   ```
   acme tokens create --env staging --name webhook
   ```

   Save the new token value. You need it in step 2.

2. **Store the new token in AWS Secrets Manager.**

   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

   Replace `<new-token>` with the value from step 1.

3. **Restart the webhook deployment.**

   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

   The pods take 1 to 2 minutes to come back up.

4. **Check that the webhook is healthy.**

   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

   The command must return status 200. If it does not, stop here. Do not go on to step 5.

5. **Revoke the old token.**

   ```
   acme tokens revoke <old-id>
   ```

   Replace `<old-id>` with the ID of the old token.
