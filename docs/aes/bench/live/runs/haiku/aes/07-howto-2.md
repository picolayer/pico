Rotating the staging webhook token takes about 5 minutes and has five steps. Run them in order, because you must not revoke the old token until the health check passes.

1. Create the new token:
   `acme tokens create --env staging --name webhook`
2. Store the new token in AWS Secrets Manager:
   `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`
3. Restart the webhook deployment:
   `kubectl rollout restart deploy/webhook -n staging`
   The pods take 1 to 2 minutes to come back.
4. Check the health endpoint:
   `curl -fsS https://staging.example.com/webhook/health`
   It must return HTTP 200.
5. Revoke the old token:
   `acme tokens revoke <old-id>`

If you revoke the old token before step 4 passes, the webhook stops working. Not verified: I have not run these commands against your staging environment, so the exact output and timing may differ.
