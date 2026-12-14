Rotating the staging webhook token takes about 5 minutes and has six steps. Run them in order.

1. Create the new token: `acme tokens create --env staging --name webhook`
2. Store the new token in AWS Secrets Manager: `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. Restart the webhook deployment: `kubectl rollout restart deploy/webhook -n staging`
4. Wait 1 to 2 minutes for the pods to come back.
5. Check the health endpoint: `curl -fsS https://staging.example.com/webhook/health`. It must return HTTP 200.
6. Revoke the old token: `acme tokens revoke <old-id>`. Run this only after step 5 passes, because revoking early stops the webhook.

Not verified: I have not run these commands against your staging environment. Replace `<new-token>` and `<old-id>` with the real values.
