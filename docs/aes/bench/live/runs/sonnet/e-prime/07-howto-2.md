Rotating the staging webhook token takes about 5 minutes. Run these steps in order:

1. **Create the new token:**
   ```
   acme tokens create --env staging --name webhook
   ```
   Copy the new token value and note the ID of the old token for step 5.

2. **Store it in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Restart the webhook deployment:**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   Pods take 1 to 2 minutes to come back up.

4. **Check the webhook health endpoint:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   This must return 200 before you go on.

5. **Revoke the old token:**
   ```
   acme tokens revoke <old-id>
   ```

Do not run step 5 until step 4 passes. If you revoke the old token while the webhook still uses it, the webhook stops working. If the health check fails, leave the old token active while you investigate.
