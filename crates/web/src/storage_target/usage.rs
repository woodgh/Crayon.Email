use super::*;

pub(super) async fn read<S: Store>(
    State(core): State<MailCore<S>>, headers: HeaderMap,
) -> Api<Json<Value>> {
    let session = token(&headers)?;
    let (saved, local) = work(move || {
        let saved = core.prepared_storage(&session)?;
        let local = if saved.is_none() { core.local_volume_capacity(&session)? } else { None };
        Ok((saved, local))
    }).await?;
    let Some(saved) = saved else {
        return Ok(Json(json!([{"name":"localVolume","used":local.map(|(t,a)| t.saturating_sub(a)), "total":local.map(|(t,_)| t)}])));
    };
    let target: Target = serde_json::from_str(&saved).map_err(|_| failed())?;
    let client = super::super::sso::https_client().ok_or_else(failed)?;
    let rows = match &target {
        Target::Postgres { project, credential } => {
            let sql = "SELECT pg_database_size(current_database()) AS bytes";
            let request = target.request(sql)?;
            let disk = Request::get(format!("https://api.supabase.com/v1/projects/{project}/config/disk"))
                .header(header::AUTHORIZATION, format!("Bearer {credential}")).body(Body::empty()).map_err(|_| failed())?;
            let (db, disk) = tokio::join!(request_json(&client, request), request_json(&client, disk));
            let used = db.ok().and_then(|v| v[0]["bytes"].as_u64());
            let total = disk.ok().and_then(|v| v["attributes"]["size_gb"].as_u64()).and_then(|gb| gb.checked_mul(1 << 30));
            json!([{"name":"Supabase","used":used,"total":total}])
        }
        Target::D1 { account, bucket, credential, .. } => {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_| failed())?.as_secs() as i64;
            let start = mail_parser::DateTime::from_timestamp(now - 86400).to_rfc3339();
            let query_text = "query Bucket($account:string!,$bucket:string!,$start:Time!){viewer{accounts(filter:{accountTag:$account}){r2StorageAdaptiveGroups(limit:1,filter:{bucketName:$bucket,datetime_geq:$start},orderBy:[datetime_DESC]){dimensions{datetime} max{payloadSize metadataSize}}}}}";
            let analytics = Request::post("https://api.cloudflare.com/client/v4/graphql")
                .header(header::AUTHORIZATION, format!("Bearer {credential}"))
                .header(header::CONTENT_TYPE,"application/json")
                .body(Body::from(json!({"query":query_text,"variables":{"account":account,"bucket":bucket,"start":start}}).to_string())).map_err(|_| failed())?;
            let (db, bucket) = tokio::join!(query(&client,&target,"SELECT 1"), request_json(&client,analytics));
            let db_used = db.ok().and_then(|v| v["result"][0]["meta"]["size_after"].as_u64());
            let bucket_used = bucket.ok().and_then(|v| {
                let sample = v.pointer("/data/viewer/accounts/0/r2StorageAdaptiveGroups/0/max")?;
                sample["payloadSize"].as_u64()?.checked_add(sample["metadataSize"].as_u64()?)
            });
            json!([{"name":"D1","used":db_used,"limit":"d1PlanCapacity"},{"name":"R2","used":bucket_used,"limit":"bucketUnlimited"}])
        }
    };
    Ok(Json(rows))
}
