use std::time::Duration;

use axum::{extract::State, http::StatusCode, response::Response};
use tokio::time::{Instant, sleep_until};

use super::{Body, ok};
use crate::{
    errors::{AppError, ErrorResponse, Result},
    exec,
    models::*,
    services::supabase::{self, SignUp},
    state::AppState,
    validation::{self, Checker},
};

/// Shared by registration and by later corrections, so both apply the same rules.
/// Call `finish` on the checker before using the result.
pub fn check_identity(c: &mut Checker, i: IdentityInput) -> serde_json::Value {
    let (first, surname, middle) = (validation::line(&i.first_name), validation::line(&i.surname), validation::optional(i.middle_name));
    c.length(&first, 1, 60, "first_name");
    c.length(&surname, 1, 60, "surname");
    c.length(middle.as_deref().unwrap_or("-"), 1, 60, "middle_name");
    for (name, field) in [(&first, "first_name"), (&surname, "surname")] {
        c.check(!name.contains(|ch: char| ch.is_ascii_digit() || "<>@/\\".contains(ch)), field, "Names cannot contain numbers or symbols.");
    }
    c.check(matches!(i.affiliation.as_str(), "student" | "alumni"), "affiliation", "Choose Student or Alumni.");
    let phone = c.parse(validation::phone(&i.phone), "phone");
    let student_id = c.parse(validation::student_id(&i.student_id), "student_id");
    let birthdate = c.parse(validation::birthdate(i.birthdate), "birthdate");
    serde_json::json!({ "first_name": first, "middle_name": middle, "surname": surname, "birthdate": birthdate, "phone": phone,
        "student_id": student_id, "affiliation": i.affiliation, "department_id": i.department_id })
}

#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct Registered {
    pub message: &'static str,
}

/// Creates an account. The answer is identical, and takes the same time, whether or not the email or
/// student ID is already registered.
#[utoipa::path(post, path = "/v1/register", tag = "account", request_body = Register,
    responses((status = 202, body = Data<Registered>), (status = 422, body = ErrorResponse), (status = 429, body = ErrorResponse)))]
pub async fn register(State(state): State<AppState>, Body(input): Body<Register>) -> Result<Response> {
    let answer_at = Instant::now() + Duration::from_millis(1200);
    let mut c = Checker::default();
    let email = c.parse(validation::email(&input.email), "email").unwrap_or_default();
    let strong = input.password.chars().any(char::is_alphabetic) && input.password.chars().any(char::is_numeric);
    c.check((10..=72).contains(&input.password.len()) && strong, "password", "Use 10 to 72 characters, with letters and numbers.");
    c.check(input.consent, "consent", "Agree to the privacy notice to continue.");
    let identity = check_identity(
        &mut c,
        IdentityInput {
            first_name: input.first_name,
            middle_name: input.middle_name,
            surname: input.surname,
            birthdate: input.birthdate,
            phone: input.phone,
            student_id: input.student_id,
            affiliation: input.affiliation,
            department_id: input.department_id,
        },
    );
    c.finish()?;

    let mut tx = state.db.begin(None).await?;
    let (department_ok, id_taken): (bool, bool) =
        sqlx::query_as("select exists (select from departments where id = $1 and is_active), app.student_id_taken($2)")
            .bind(input.department_id)
            .bind(identity["student_id"].as_str())
            .fetch_one(&mut *tx)
            .await?;
    tx.commit().await?;
    if !department_ok {
        return Err(AppError::field("department_id", "Choose your department."));
    }
    if id_taken {
        tracing::warn!(target: "security", "registration used a student ID that is already registered");
    } else if let SignUp::Created(user) = supabase::sign_up(&state, &email, &input.password).await? {
        let mut tx = state.db.begin(None).await?;
        match exec!(tx, "select app.create_account($1, $2)", user, &identity) {
            Ok(_) => tx.commit().await?,
            // A repeated sign-up of an unconfirmed address: the profile exists and the email was re-sent.
            Err(sqlx::Error::Database(e)) if e.constraint() == Some("profiles_pkey") => {}
            Err(error) => {
                // Never leave a login without a profile behind.
                drop(tx);
                supabase::delete_user(&state, user).await?;
                let raced = matches!(&error, sqlx::Error::Database(e) if e.constraint().is_some_and(|c| c.contains("student_id")));
                if !raced {
                    return Err(error.into());
                }
            }
        }
    }
    sleep_until(answer_at).await;
    let mut response = ok(Registered {
        message: "Check your email for a confirmation link. If nothing arrives in a few minutes, those details may already be in use. Try signing in, or contact the UBuild team.",
    });
    *response.status_mut() = StatusCode::ACCEPTED;
    Ok(response)
}
