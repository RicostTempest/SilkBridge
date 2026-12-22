use axum::{body::Body, http::{Request, StatusCode}, routing::post, Json};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::sqlite::SqlitePoolOptions;
use tower::ServiceExt;
use swagger_local_workbench::{authenticators::{inspect_script, SSO_TEMPLATE}, build_router};

async fn app() -> axum::Router {
    let db = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    swagger_local_workbench::authenticators::seed_example(&db).await.unwrap();
    build_router(db)
}
async fn call(app: &axum::Router, method: &str, path: &str, value: Value) -> (StatusCode,Value) {
    let response = app.clone().oneshot(Request::builder().method(method).uri(path).header("content-type","application/json").body(Body::from(value.to_string())).unwrap()).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status,serde_json::from_slice(&body).unwrap_or(Value::Null))
}
fn processing_script(multiplier: i32) -> String {
    format!("globalThis.plugin = {{apiVersion:1,id:'process-example',name:'计算',version:'1',parameters:[{{key:'factor',label:'倍数',type:'number',required:true}}],execute: ({{params,input}}) => ({{value: input.value * params.factor * {multiplier},nested:{{ok:true}}}})}};")
}

#[test]
fn imports_sample_and_rejects_invalid_or_unbounded_initialization() {
    let sample = inspect_script(SSO_TEMPLATE).unwrap();
    assert_eq!(sample.parameters.iter().filter(|p| p.configurable).count(), 3);
    assert_eq!(sample.parameters.iter().filter(|p| !p.configurable).count(), 6);
    assert!(inspect_script("while (true) {}").is_err());
    assert!(inspect_script("globalThis.plugin = {apiVersion:2,id:'bad',name:'bad',version:'1',execute(){return {}}}").is_err());
    assert!(inspect_script("globalThis.plugin={apiVersion:1,id:'bad',name:'bad',version:'1',parameters:[{key:'x',label:'x',type:'wrong'}],execute(){return {}}}").is_err());
    assert!(inspect_script("globalThis.plugin={apiVersion:1,id:'bad',name:'bad',version:'1',parameters:[{key:'x',label:'x',type:'string',configurable:false}],execute(){return {}}}").is_err());
}

#[tokio::test]
async fn sso_protocol_constants_cannot_be_overridden_and_existing_schemes_stay_compatible() {
    let app = app().await;
    let previous = SSO_TEMPLATE.replace(", configurable: false", "").replace("version: '1.2.0'", "version: '1.0.0'");
    assert_eq!(call(&app,"POST","/api/v1/tools/plugins",json!({"script":previous})).await.0,StatusCode::OK);
    let params = json!({"sessionUrl":"http://localhost/session","tokenUrl":"http://localhost/token","appId":"fixture-app"});
    let (status,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"sso-two-step","name":"existing","params":params})).await;
    assert_eq!(status,StatusCode::OK);
    assert_eq!(call(&app,"POST","/api/v1/tools/plugins",json!({"script":SSO_TEMPLATE})).await.0,StatusCode::OK);
    for (key,value) in [("sessionAccountField","userId"),("sessionAppField","sso_app"),("sessionCodePath","sessionCode"),("tokenSessionField","sessionCode"),("tokenAppField","sso_app"),("tokenPath","token")] {
        let mut changed = params.clone(); changed[key] = json!("override");
        assert_eq!(call(&app,"PUT",&format!("/api/v1/tools/profiles/{}",profile["id"]),json!({"pluginId":"sso-two-step","name":"existing","params":changed})).await.0,StatusCode::BAD_REQUEST);
        assert_eq!(profile["params"][key],value);
    }
    let (status,saved)=call(&app,"PUT",&format!("/api/v1/tools/profiles/{}",profile["id"]),json!({"pluginId":"sso-two-step","name":"existing","params":params})).await;
    assert_eq!(status,StatusCode::OK); assert_eq!(saved["params"],profile["params"]);
}

#[tokio::test]
async fn declared_call_inputs_are_required_typed_and_independent_of_saved_parameters() {
    let app = app().await;
    let script = "globalThis.plugin={apiVersion:1,id:'call-inputs',name:'调用输入',version:'1',parameters:[{key:'region',label:'方案区域',type:'string',default:'scheme'}],inputs:[{key:'email',label:'邮箱',type:'string',required:true},{key:'region',label:'调用区域',type:'number',default:0},{key:'enabled',label:'启用',type:'boolean',default:false}],execute:({params,input})=>({token:input.email+':'+input.region,name:params.region,enabled:input.enabled})};";
    assert_eq!(call(&app,"POST","/api/v1/tools/plugins",json!({"script":script})).await.0,StatusCode::OK);
    let (_,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"call-inputs","name":"scheme","params":{}})).await;
    let id=profile["id"].as_i64().unwrap();
    assert_eq!(profile["params"],json!({"region":"scheme"}));
    for input in [json!({}),json!({"email":" "}),json!({"email":1}),json!({"email":"fixture","region":"wrong"}),json!({"email":"fixture","enabled":1}),json!({"email":"fixture","unknown":true})] {
        assert_eq!(call(&app,"POST",&format!("/api/v1/tools/profiles/{id}/run"),json!({"input":input})).await.0,StatusCode::BAD_REQUEST);
    }
    let (status,result)=call(&app,"POST",&format!("/api/v1/tools/profiles/{id}/run"),json!({"input":{"email":"fixture"}})).await;
    assert_eq!(status,StatusCode::OK); assert_eq!(result["result"],json!({"token":"fixture:0","name":"scheme","enabled":false}));
    let (_,project)=call(&app,"POST","/api/v1/projects",json!({"name":"input-auth"})).await;
    let project_id=project["id"].as_i64().unwrap();
    let (_,source)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/sources"),json!({"name":"auth","url":"http://localhost/swagger","authenticator_type":"JS_PLUGIN","authenticator_profile_id":id})).await;
    let (status,result)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/authenticator/token"),json!({"sourceId":source["id"],"input":{"email":"fixture","region":7}})).await;
    assert_eq!(status,StatusCode::OK,"{result}"); assert_eq!(result["token"],"fixture:7");
    let (_,profiles)=call(&app,"GET","/api/v1/tools/profiles",json!({})).await;
    assert_eq!(profiles[0]["params"],json!({"region":"scheme"}));
    let (_,flow)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/flows"),json!({"name":"typed-input","definition":{"version":1,"nodes":[{"id":"tool","type":"TOOL","config":{"profileId":id,"input":{"email":"${input.email}","region":"${input.region}"}}}]}})).await;
    let (_,result)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/flows/{}/runs",flow["id"]),json!({"input":{"email":"flow","region":3}})).await;
    assert_eq!(result["run"]["status"],"PASSED");
}

#[tokio::test]
async fn role_authentication_uses_profiles_without_environment_bindings() {
    let app = app().await;
    let script = "globalThis.plugin={apiVersion:1,id:'role-auth',name:'角色认证',version:'1',parameters:[{key:'region',label:'区域',type:'string',default:'A'}],inputs:[{key:'account',label:'账号',type:'string',required:true}],execute:({params,input})=>({token:params.region+':'+input.account,tokenHeader:'ktoken'})};";
    assert_eq!(call(&app,"POST","/api/v1/tools/plugins",json!({"script":script})).await.0,StatusCode::OK);
    let (_,project)=call(&app,"POST","/api/v1/projects",json!({"name":"roles-without-environment"})).await;
    let project_id=project["id"].as_i64().unwrap();
    for region in ["A","B"] {
        let (_,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"role-auth","name":region,"params":{"region":region}})).await;
        let payload=json!({"profileId":profile["id"],"input":{"account":"fixture"}});
        let (status,result)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/authenticator/token"),payload.clone()).await;
        assert_eq!(status,StatusCode::OK,"{result}");
        assert_eq!(result["token"],format!("{region}:fixture")); assert_eq!(result["tokenHeader"],"ktoken");
        // An unrelated or absent environment must not affect direct profile execution.
        let (status,_)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/authenticator/token"),json!({"profileId":profile["id"],"sourceId":999999,"tokenHeader":"X-Role","input":{"account":"fixture"}})).await;
        assert_eq!(status,StatusCode::OK);
        let (status,_)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/authenticator/token"),json!({"profileId":profile["id"],"input":{}})).await;
        assert_eq!(status,StatusCode::BAD_REQUEST);
        assert_eq!(call(&app,"POST","/api/v1/projects/999999/authenticator/token",payload).await.0,StatusCode::BAD_REQUEST);
    }
    let (_,sources)=call(&app,"GET",&format!("/api/v1/projects/{project_id}/sources"),json!({})).await;
    assert_eq!(sources,json!([]));
}

#[tokio::test]
async fn multiple_parameter_sets_hot_replacement_and_disable() {
    let app = app().await;
    assert_eq!(call(&app,"POST","/api/v1/tools/plugins",json!({"script":processing_script(1)})).await.0,StatusCode::OK);
    let mut ids = Vec::new();
    for factor in [2,5] {
        let (status,profile) = call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"process-example","name":format!("factor-{factor}"),"params":{"factor":factor}})).await;
        assert_eq!(status,StatusCode::OK); ids.push(profile["id"].as_i64().unwrap());
        let (status,result) = call(&app,"POST",&format!("/api/v1/tools/profiles/{}/run",ids.last().unwrap()),json!({"input":{"value":3}})).await;
        assert_eq!(status,StatusCode::OK); assert_eq!(result["result"]["value"],factor*3);
    }
    assert_eq!(call(&app,"DELETE","/api/v1/tools/plugins/process-example",json!({})).await.0,StatusCode::BAD_REQUEST);
    assert_eq!(call(&app,"POST","/api/v1/tools/plugins",json!({"script":processing_script(10)})).await.0,StatusCode::OK);
    let (_,result) = call(&app,"POST",&format!("/api/v1/tools/profiles/{}/run",ids[0]),json!({"input":{"value":3}})).await;
    assert_eq!(result["result"]["value"],60);
    let incompatible = processing_script(1).replace("'factor'","'renamed'");
    assert_eq!(call(&app,"POST","/api/v1/tools/plugins",json!({"script":incompatible})).await.0,StatusCode::BAD_REQUEST);
    assert_eq!(call(&app,"PUT","/api/v1/tools/plugins/process-example",json!({"enabled":false})).await.0,StatusCode::NO_CONTENT);
    assert_eq!(call(&app,"POST",&format!("/api/v1/tools/profiles/{}/run",ids[0]),json!({"input":{}})).await.0,StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn generic_results_are_available_to_downstream_flow_nodes() {
    let app = app().await;
    call(&app,"POST","/api/v1/tools/plugins",json!({"script":processing_script(1)})).await;
    let (_,profile) = call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"process-example","name":"flow","params":{"factor":4}})).await;
    let (_,project) = call(&app,"POST","/api/v1/projects",json!({"name":"flow-test"})).await;
    let project_id=project["id"].as_i64().unwrap(); let profile_id=profile["id"].as_i64().unwrap();
    let (_,flow) = call(&app,"POST",&format!("/api/v1/projects/{project_id}/flows"),json!({"name":"tool-flow","definition":{"version":1,"nodes":[
        {"id":"tool","type":"TOOL","config":{"profileId":profile_id,"input":{"value":"${input.value}"}}},
        {"id":"verify","type":"ASSERT","config":{"left":"${nodes.tool.result.value}","operator":"eq","right":28}}
    ]}})).await;
    let flow_id=flow["id"].as_i64().unwrap();
    let (status,result) = call(&app,"POST",&format!("/api/v1/projects/{project_id}/flows/{flow_id}/runs"),json!({"input":{"value":7}})).await;
    assert_eq!(status,StatusCode::OK); assert_eq!(result["run"]["status"],"PASSED");
    let output:Value=serde_json::from_str(result["nodes"][0]["outputJson"].as_str().unwrap()).unwrap();
    assert_eq!(output["result"]["value"],28);
    assert_eq!(call(&app,"DELETE",&format!("/api/v1/tools/profiles/{profile_id}"),json!({})).await.0,StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn sso_plugin_and_legacy_source_use_the_same_runtime() {
    async fn session(axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String,String>>, headers: axum::http::HeaderMap) -> Json<Value> {
        assert_eq!(query.get("userId").unwrap(),"test-user"); assert_eq!(headers["sso_app"],"example-app");
        Json(json!({"sessionCode":"mock-session"}))
    }
    async fn token(axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String,String>>) -> Json<Value> {
        assert_eq!(query.get("sessionCode").unwrap(),"mock-session"); Json(json!({"token":"mock-token"}))
    }
    let listener=tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap(); let base=format!("http://{}",listener.local_addr().unwrap());
    let server=tokio::spawn(async move { axum::serve(listener,axum::Router::new().route("/session",post(session)).route("/token",post(token))).await.unwrap(); });
    let app=app().await;
    let (_,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"sso-two-step","name":"mock","params":{"sessionUrl":format!("{base}/session"),"tokenUrl":format!("{base}/token"),"appId":"example-app"}})).await;
    let profile_id=profile["id"].as_i64().unwrap();
    let (status,result)=call(&app,"POST",&format!("/api/v1/tools/profiles/{profile_id}/run"),json!({"input":{"account":"test-user"}})).await;
    assert_eq!(status,StatusCode::OK,"{result}"); assert_eq!(result["result"]["token"],"mock-token");
    let (_,project)=call(&app,"POST","/api/v1/projects",json!({"name":"sso"})).await; let project_id=project["id"].as_i64().unwrap();
    for kind in ["JS_PLUGIN","SSO_TWO_STEP"] {
        let (_,source)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/sources"),json!({"name":kind,"url":format!("{base}/swagger"),"auth_header":"ktoken","authenticator_type":kind,"authenticator_profile_id": if kind=="JS_PLUGIN" {json!(profile_id)} else {Value::Null}, "sso_session_url":format!("{base}/session"),"sso_token_url":format!("{base}/token"),"sso_app_id":"example-app"})).await;
        let (list_status,sources)=call(&app,"GET",&format!("/api/v1/projects/{project_id}/sources"),json!({})).await;
        assert_eq!(list_status,StatusCode::OK,"{sources}");
        assert!(sources.as_array().unwrap().iter().any(|item| item["id"] == source["id"] && item["authenticatorProfileId"] == source["authenticatorProfileId"]));
        let (status,result)=call(&app,"POST",&format!("/api/v1/projects/{project_id}/authenticator/token"),json!({"sourceId":source["id"],"account":"test-user"})).await;
        assert_eq!(status,StatusCode::OK,"{result}"); assert_eq!(result["token"],"mock-token"); assert_eq!(result["tokenHeader"],"ktoken");
    }
    assert_eq!(call(&app,"DELETE",&format!("/api/v1/tools/profiles/{profile_id}"),json!({})).await.0,StatusCode::BAD_REQUEST);
    server.abort();
}

#[tokio::test]
async fn rejects_invalid_params_bindings_and_non_object_results() {
    let app=app().await;
    call(&app,"POST","/api/v1/tools/plugins",json!({"script":processing_script(1)})).await;
    for params in [json!({}),json!({"factor":"bad"}),json!({"factor":2,"unknown":1}),json!({"factor":{"credentialRef":"injected"}})] {
        assert_eq!(call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"process-example","name":"bad","params":params})).await.0,StatusCode::BAD_REQUEST);
    }
    let (_,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"process-example","name":"valid","params":{"factor":2}})).await;
    let id=profile["id"].as_i64().unwrap();
    assert_eq!(call(&app,"POST",&format!("/api/v1/tools/profiles/{id}/run"),json!({"input":[]})).await.0,StatusCode::BAD_REQUEST);
    let bad="globalThis.plugin={apiVersion:1,id:'bad-return',name:'bad',version:'1',execute:()=>['bad']};";
    call(&app,"POST","/api/v1/tools/plugins",json!({"script":bad})).await;
    let (_,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"bad-return","name":"bad","params":{}})).await;
    assert_eq!(call(&app,"POST",&format!("/api/v1/tools/profiles/{}/run",profile["id"]),json!({"input":{}})).await.0,StatusCode::UNPROCESSABLE_ENTITY);
    let throwing="globalThis.plugin={apiVersion:1,id:'throws',name:'throws',version:'1',execute:()=>{throw new Error('private-token-value')}};";
    call(&app,"POST","/api/v1/tools/plugins",json!({"script":throwing})).await;
    let (_,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"throws","name":"throwing","params":{}})).await;
    let (status,result)=call(&app,"POST",&format!("/api/v1/tools/profiles/{}/run",profile["id"]),json!({"input":{}})).await;
    assert_eq!(status,StatusCode::UNPROCESSABLE_ENTITY); assert!(!result.to_string().contains("private-token-value"));
}

#[tokio::test]
async fn backup_does_not_rebind_to_a_different_profile_with_the_same_id() {
    let source_app = app().await;
    call(&source_app, "POST", "/api/v1/tools/plugins", json!({"script":processing_script(1)})).await;
    let (_,profile) = call(&source_app, "POST", "/api/v1/tools/profiles", json!({"pluginId":"process-example","name":"original","params":{"factor":2}})).await;
    let (_,project) = call(&source_app, "POST", "/api/v1/projects", json!({"name":"backup-test"})).await;
    call(&source_app,"POST", &format!("/api/v1/projects/{}/flows",project["id"]), json!({"name":"tool-flow","definition":{"version":1,"nodes":[{"id":"tool","type":"TOOL","config":{"profileId":profile["id"],"input":{"value":4}}}]}})).await;
    let (_,backup) = call(&source_app,"GET","/api/v1/backup/export",json!({})).await;
    let destination = app().await;
    call(&destination, "POST", "/api/v1/tools/plugins", json!({"script":processing_script(1)})).await;
    let (_,other) = call(&destination,"POST","/api/v1/tools/profiles",json!({"pluginId":"process-example","name":"unrelated","params":{"factor":100}})).await;
    assert_eq!(other["id"],profile["id"]);
    assert_eq!(call(&destination,"POST","/api/v1/backup/import",backup.clone()).await.0,StatusCode::BAD_REQUEST);
    let (_,projects) = call(&destination,"GET","/api/v1/projects",json!({})).await;
    assert!(projects.as_array().unwrap().is_empty(), "preflight must reject before creating projects");
    assert_eq!(call(&source_app,"POST","/api/v1/backup/import",backup).await.0,StatusCode::OK);
}

#[cfg(windows)]
#[tokio::test]
async fn secrets_remain_in_os_store_and_blank_edits_preserve_them() {
    let app = app().await;
    let script="globalThis.plugin={apiVersion:1,id:'secret-test',name:'secret',version:'1',parameters:[{key:'password',label:'password',type:'secret',required:true}],execute:({params})=>({matched:params.password==='fixture-secret'})};";
    call(&app,"POST","/api/v1/tools/plugins",json!({"script":script})).await;
    let (status,profile)=call(&app,"POST","/api/v1/tools/profiles",json!({"pluginId":"secret-test","name":"test","params":{"password":"fixture-secret"}})).await;
    assert_eq!(status,StatusCode::OK,"{profile}");
    let id = profile["id"].as_i64().unwrap();
    let (_,edited)=call(&app,"PUT",&format!("/api/v1/tools/profiles/{id}"),json!({"pluginId":"secret-test","name":"test","params":{"password":""}})).await;
    let (run_status,result)=call(&app,"POST",&format!("/api/v1/tools/profiles/{id}/run"),json!({"input":{}})).await;
    let delete_status=call(&app,"DELETE",&format!("/api/v1/tools/profiles/{id}"),json!({})).await.0;
    assert_eq!(delete_status,StatusCode::NO_CONTENT);
    assert!(profile["params"].get("password").is_none());
    assert_eq!(edited["secretKeys"],json!(["password"]));
    assert_eq!(run_status,StatusCode::OK); assert_eq!(result["result"]["matched"],true);
}
