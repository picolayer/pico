# How to rotate the staging webhook API token

This takes about 5 minutes. Revoke the old token only after the health check passes. If you revoke it sooner, the webhook stops working.

## Steps

1. **Create a new token.**

   ```
   acme tokens create --env staging --name webhook
   ```

   Copy the new token value from the output. You need it in step 2.

2. **Store the new token in AWS Secrets Manager.**

   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

   Replace `<new-token>` with the value from step 1.

3. **Restart the webhook.**

   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

   The pods take 1 to 2 minutes to restart.

4. **Check that the webhook works.**

   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

   The command must return status 200. If it does not, stop here. Keep the old token active and investigate.

5. **Revoke the old token.**

   ```
   acme tokens revoke <old-id>
   ```

   Replace `<old-id>` with the ID of the old token. Run this step only after step 4 passes.
