//! @implements UC-001
#![forbid(unsafe_code)]

use laravel::axum::{body::Bytes, http::HeaderMap};
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use relay_domain::{Agent, Decision, Refusal, State, Task, decide};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_routing(|routing, _| {
        routing.routes(simulator).api(routes).health("/up");
    })
}

fn routes(route: &mut Router) {
    route.post("/assignments/next", next_assignment);
}

// Serde also accepts positional arrays for ordinary structs. Untagged struct
// variants restrict every object in this wire format to a JSON map.
#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum RequestBody {
    Snapshot {
        tasks: Vec<TaskInput>,
        agents: Vec<AgentInput>,
    },
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum TaskInput {
    Task {
        id: String,
        skill: String,
        #[serde(deserialize_with = "read_state")]
        state: State,
        after: Vec<String>,
    },
}

fn read_state<'de, D: serde::Deserializer<'de>>(input: D) -> std::result::Result<State, D::Error> {
    match String::deserialize(input)?.as_str() {
        "pending" => Ok(State::Pending),
        "running" => Ok(State::Running),
        "done" => Ok(State::Done),
        _ => Err(serde::de::Error::custom("unknown task state")),
    }
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum AgentInput {
    Agent {
        id: String,
        skills: Vec<String>,
        available: bool,
    },
}

type Reply = (StatusCode, Json<Value>);

fn refusal(status: StatusCode, code: &'static str) -> Reply {
    (status, Json(json!({ "refusal": code })))
}

async fn next_assignment(headers: HeaderMap, body: Bytes) -> Reply {
    let media = headers
        .get("content-type")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.split(';').next())
        .unwrap_or("")
        .trim();
    if !media.eq_ignore_ascii_case("application/json") {
        return refusal(StatusCode::UNSUPPORTED_MEDIA_TYPE, "unsupported-media-type");
    }

    // Decode the original bytes so strings such as "true" never become booleans.
    let Ok(RequestBody::Snapshot { tasks, agents }) = serde_json::from_slice(&body) else {
        return refusal(StatusCode::BAD_REQUEST, "request-unreadable");
    };
    let tasks: Vec<_> = tasks
        .into_iter()
        .map(
            |TaskInput::Task {
                 id,
                 skill,
                 state,
                 after,
             }| Task {
                id,
                skill,
                state,
                after,
            },
        )
        .collect();
    let agents: Vec<_> = agents
        .into_iter()
        .map(
            |AgentInput::Agent {
                 id,
                 skills,
                 available,
             }| Agent {
                id,
                skills,
                available,
            },
        )
        .collect();

    let decision = match decide(&tasks, &agents) {
        Ok(Decision::Assign { task, agent }) => {
            json!({"decision":"assign", "task":task, "agent":agent})
        }
        Ok(Decision::NoMatchingAgent) => json!({"decision":"wait", "reason":"no-matching-agent"}),
        Ok(Decision::WorkInProgress) => json!({"decision":"wait", "reason":"work-in-progress"}),
        Ok(Decision::Complete) => json!({"decision":"complete"}),
        Err(reason) => {
            return refusal(
                StatusCode::UNPROCESSABLE_ENTITY,
                match reason {
                    Refusal::InvalidSnapshot => "invalid-snapshot",
                    Refusal::InvalidDependency => "invalid-dependency",
                },
            );
        }
    };
    (StatusCode::OK, Json(decision))
}

// Static assets have no session or cookies. Keep them outside the API middleware group.
fn simulator(route: &mut Router) {
    route.get("/", || async {
        laravel::axum::response::Html(include_str!("../ui/index.html"))
    });
    route.get("/simulator.css", || async {
        (
            [("content-type", "text/css; charset=utf-8")],
            include_str!("../ui/simulator.css"),
        )
    });
    route.get("/simulator.js", || async {
        (
            [("content-type", "text/javascript; charset=utf-8")],
            concat!(
                "const examples = ",
                include_str!(concat!(env!("OUT_DIR"), "/inputs.json")),
                ";\n",
                include_str!("../ui/simulator.js")
            ),
        )
    });
}
