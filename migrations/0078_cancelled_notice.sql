-- Older versions retained failure-notice bookkeeping when a failed job was cancelled.
UPDATE delivery_queue SET reported=0, report_due=0
WHERE state='cancelled' AND reported IN (0,1) AND typeof(report_due)='integer' AND report_due>0;
