use leptos::ev;
use leptos::prelude::*;

use crate::server_functions::booking::{submit_booking_request, BookingRequest};

#[component]
pub fn ContactForm() -> impl IntoView {
    let client_name = RwSignal::new(String::new());
    let client_phone = RwSignal::new(String::new());
    let bike_type = RwSignal::new("MTB (Горный)".to_string());
    let visit_date = RwSignal::new(String::new());
    let problem_desc = RwSignal::new(String::new());
    let local_error = RwSignal::new(Option::<String>::None);

    let submit_action = Action::new(|data: &BookingRequest| {
        let payload = data.clone();
        async move { submit_booking_request(payload).await }
    });

    let on_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        local_error.set(None);

        let name_val = client_name.get();
        let phone_val = client_phone.get();

        if name_val.trim().is_empty() {
            local_error.set(Some("Пожалуйста, введите ваше имя.".to_string()));
            return;
        }
        if phone_val.trim().is_empty() {
            local_error.set(Some("Пожалуйста, введите телефон или Telegram.".to_string()));
            return;
        }

        submit_action.dispatch(BookingRequest {
            client_name: name_val,
            client_phone: phone_val,
            bike_type: bike_type.get(),
            visit_date: visit_date.get(),
            problem_desc: problem_desc.get(),
        });
    };

    // Очищаем поля после успешного ответа сервера
    Effect::new(move |_| {
        if let Some(Ok(_)) = submit_action.value().get() {
            client_name.set(String::new());
            client_phone.set(String::new());
            visit_date.set(String::new());
            problem_desc.set(String::new());
        }
    });

    let is_pending = move || submit_action.pending().get();

    view! {
        // Форма онлайн-записи
        <section id="booking" class="py-12 sm:py-20 max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
            <div class="bg-white rounded-3xl border border-gray-200 shadow-xl p-6 sm:p-10 lg:p-12">
                <div class="text-center max-w-xl mx-auto mb-8">
                    <span class="text-brand-accent font-semibold text-sm uppercase tracking-wider">
                        "Без очередей"
                    </span>
                    <h2 class="font-display font-extrabold text-3xl text-gray-900 mt-1">
                        "Записаться на ремонт"
                    </h2>
                    <p class="text-gray-600 text-sm mt-2">
                        "Оставьте заявку — мастер свяжется с вами в течение 15 минут, подтвердит время и ответит на вопросы."
                    </p>
                </div>

                <form id="booking-form" on:submit=on_submit class="space-y-5" novalidate=true>
                    <div class="grid sm:grid-cols-2 gap-5">
                        <div>
                            <label for="client-name" class="block text-sm font-medium text-gray-700 mb-1.5">
                                "Ваше имя *"
                            </label>
                            <input
                                type="text"
                                id="client-name"
                                required=true
                                placeholder="Алексей"
                                prop:value=move || client_name.get()
                                on:input=move |ev| client_name.set(event_target_value(&ev))
                                class="w-full px-4 py-3 rounded-xl border border-gray-300 focus:ring-2 focus:ring-brand-accent"
                            />
                        </div>

                        <div>
                            <label for="client-phone" class="block text-sm font-medium text-gray-700 mb-1.5">
                                "Телефон или Telegram *"
                            </label>
                            <input
                                type="text"
                                id="client-phone"
                                required=true
                                placeholder="+7 (999) 123-45-67 или @username"
                                prop:value=move || client_phone.get()
                                on:input=move |ev| client_phone.set(event_target_value(&ev))
                                class="w-full px-4 py-3 rounded-xl border border-gray-300 focus:ring-2 focus:ring-brand-accent"
                            />
                        </div>
                    </div>

                    <div class="grid sm:grid-cols-2 gap-5">
                        <div>
                            <label for="bike-type" class="block text-sm font-medium text-gray-700 mb-1.5">
                                "Тип велосипеда"
                            </label>
                            <select
                                id="bike-type"
                                prop:value=move || bike_type.get()
                                on:change=move |ev| bike_type.set(event_target_value(&ev))
                                class="w-full px-4 py-3 rounded-xl border border-gray-300 bg-white focus:ring-2 focus:ring-brand-accent"
                            >
                                <option value="MTB (Горный)">"MTB (Горный / Хардтейл / Двухподвес)"</option>
                                <option value="Gravel / Шоссе">"Гравийный (Gravel) / Шоссейный"</option>
                                <option value="Городской / Складной">"Городской / Прогулочный / Складной"</option>
                                <option value="Электровелосипед">"Электровелосипед (E-Bike)"</option>
                                <option value="BMX / Детский">"BMX / Подростковый / Детский"</option>
                            </select>
                        </div>

                        <div>
                            <label for="visit-date" class="block text-sm font-medium text-gray-700 mb-1.5">
                                "Желаемая дата визита"
                            </label>
                            <input
                                type="date"
                                id="visit-date"
                                prop:value=move || visit_date.get()
                                on:input=move |ev| visit_date.set(event_target_value(&ev))
                                class="w-full px-4 py-3 rounded-xl border border-gray-300 focus:ring-2 focus:ring-brand-accent"
                            />
                        </div>
                    </div>

                    <div>
                        <label for="problem-desc" class="block text-sm font-medium text-gray-700 mb-1.5">
                            "Какие работы требуются или что беспокоит"
                        </label>
                        <textarea
                            id="problem-desc"
                            rows="3"
                            placeholder="Например: нужно сезонное ТО, скрипит задний тормоз и плохо переключаются скорости."
                            prop:value=move || problem_desc.get()
                            on:input=move |ev| problem_desc.set(event_target_value(&ev))
                            class="w-full px-4 py-3 rounded-xl border border-gray-300 focus:ring-2 focus:ring-brand-accent"
                        />
                    </div>

                    <button
                        type="submit"
                        disabled=is_pending
                        class="w-full py-4 px-6 rounded-xl bg-brand-accent hover:bg-brand-accentHover text-white font-semibold disabled:opacity-50"
                    >
                        {move || if is_pending() { "Отправка заявки..." } else { "Отправить заявку мастеру" }}
                    </button>

                    {move || local_error.get().map(|msg| view! {
                        <p role="alert" class="text-sm text-red-600 text-center">{msg}</p>
                    })}

                    {move || submit_action.value().get().map(|res| match res {
                        Ok(ok_msg) => view! {
                            <p role="status" class="text-sm text-green-700 text-center">{ok_msg}</p>
                        }.into_any(),
                        Err(err) => view! {
                            <p role="alert" class="text-sm text-red-600 text-center">{err.to_string()}</p>
                        }.into_any(),
                    })}
                </form>
            </div>
        </section>
    }
}
