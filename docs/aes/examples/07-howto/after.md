Rotating the staging webhook token takes about 5 minutes. Revoke the old token last, or the webhook stops working.

1. Create a new token and copy it:

   ```sh
   acme tokens create --env staging --name webhook
   ```

2. Save it in AWS Secrets Manager:

   ```sh
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. Restart the webhook so it reads the new token. The pods take 1 to 2 minutes to come back.

   ```sh
   kubectl rollout restart deploy/webhook -n staging
   ```

4. Check that the webhook answers 200:

   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```

5. Revoke the old token:

   ```sh
   acme tokens revoke <old-id>
   ```
