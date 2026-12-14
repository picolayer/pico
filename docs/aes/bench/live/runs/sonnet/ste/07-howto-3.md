To rotate the API token for the staging webhook, do these steps. The task takes about 5 minutes.

1. Create a new token.

   ```
   acme tokens create --env staging --name webhook
   ```

2. Store the new token in AWS Secrets Manager. Replace `<new-token>` with the new token.

   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook deployment.

   ```
   kubectl rollout restart deploy/webhook -n staging
   ```

   The pods take 1 to 2 minutes to start again.

4. Check that the webhook is healthy.

   ```
   curl -fsS https://staging.example.com/webhook/health
   ```

   The command must return 200. If it returns a different code, do not continue to step 5.

5. Revoke the old token. Replace `<old-id>` with the ID of the old token.

   **CAUTION: Do not revoke the old token before step 4 passes. The webhook stops if the new token does not work.**

   ```
   acme tokens revoke <old-id>
   ```
