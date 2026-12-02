use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookingRequest {
    pub client_name: String,
    pub client_phone: String,
    pub bike_type: String,
    pub visit_date: String,
    pub problem_desc: String,
}

#[server(SubmitBookingRequest, "/api")]
pub async fn submit_booking_request(req: BookingRequest) -> Result<String, ServerFnError> {
    let client_name = req.client_name.trim().to_string();
    let client_phone = req.client_phone.trim().to_string();
    let bike_type = req.bike_type.trim().to_string();
    let visit_date = req.visit_date.trim().to_string();
    let problem_desc = req.problem_desc.trim().to_string();

    if client_name.is_empty() {
        return Err(ServerFnError::new("Укажите ваше имя."));
    }
    if client_phone.is_empty() {
        return Err(ServerFnError::new("Укажите телефон или Telegram."));
    }
    if bike_type.is_empty() {
        return Err(ServerFnError::new("Выберите тип велосипеда."));
    }

    #[cfg(feature = "ssr")]
    {
        // Здесь на стороне сервера (Axum + Tokio) можно сохранить заявку в БД,
        // отправить уведомление в Telegram/SMTP или записать в лог:
        tracing::info!(
            target: "booking",
            client_name = %client_name,
            client_phone = %client_phone,
            bike_type = %bike_type,
            visit_date = %visit_date,
            problem_desc_len = problem_desc.len(),
            "New bike repair booking request received"
        );
    }

    Ok("Заявка отправлена! Мастер свяжется с вами в течение 15 минут.".to_string())
}
