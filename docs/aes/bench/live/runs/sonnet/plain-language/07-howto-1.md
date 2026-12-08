# Rotate the staging webhook API token

This takes about 5 minutes. Do the steps in order.

1. **Create a new token.**
   ```
   acme tokens create --env staging --name webhook
   ```
   Copy the new token from the output. Note the ID of the old token. You need it in step 5.

2. **Store the new token.**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook.**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. **Check that the webhook works.**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   The check must return 200. If it does not, do not go on to step 5.

5. **Revoke the old token.**
   ```
   acme tokens revoke <old-id>
   ```
   Run this only after step 4 passes. If you revoke the old token too early, the webhook stops working.
