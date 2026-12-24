-- 1. Все активные брони с именами гостей, официантов и столиками
SELECT 
    b.booking_number,  -- номер брони
    b.booking_date,  -- дата брони
    b.booking_time,  -- время брони
    g.last_name || ' ' || g.first_name AS guest,  -- ФИО гостя
    e.last_name || ' ' || e.first_name AS waiter,  -- ФИО официанта
    t.table_number,  -- номер столика
    b.guest_count  -- количество гостей
FROM restaurant.bookings b  -- таблица броней
JOIN restaurant.guests g ON b.guest_id = g.guest_id  -- присоединяем гостей
JOIN restaurant.employees e ON b.waiter_id = e.employee_id  -- присоединяем официантов
JOIN restaurant.tables t ON b.table_id = t.table_id  -- присоединяем столики
WHERE b.status = 'активна'  -- только активные брони
ORDER BY b.booking_date, b.booking_time;  -- сортировка по дате и времени

-- 2. Количество броней по статусам
SELECT status, COUNT(*) AS count  -- статус и количество
FROM restaurant.bookings  -- таблица броней
GROUP BY status  -- группировка по статусу
ORDER BY count DESC;  -- сортировка по количеству (по убыванию)

-- 3. Загрузка залов: количество броней и гостей по залам
SELECT 
    h.name AS hall_name,  -- название зала
    COUNT(b.booking_id) AS bookings_count,  -- количество броней
    COALESCE(SUM(b.guest_count), 0) AS total_guests  -- общее число гостей (0, если нет броней)
FROM restaurant.halls h  -- таблица залов
LEFT JOIN restaurant.tables t ON t.hall_id = h.hall_id  -- присоединяем столики
LEFT JOIN restaurant.bookings b ON b.table_id = t.table_id  -- присоединяем брони
GROUP BY h.name  -- группировка по залу
ORDER BY total_guests DESC;  -- сортировка по числу гостей

-- 4. Свободные столики на конкретную дату и время (завтра в 18:00)
SELECT t.table_id, t.table_number, t.capacity, t.table_type, h.name AS hall_name  -- данные столика и зала
FROM restaurant.tables t  -- таблица столиков
JOIN restaurant.halls h ON t.hall_id = h.hall_id  -- присоединяем залы
WHERE t.table_id NOT IN (  -- исключаем столики, на которые уже есть активная бронь
    SELECT b.table_id FROM restaurant.bookings b  -- подзапрос: столики с бронью
    WHERE b.booking_date = CURRENT_DATE + 1  -- на завтра
      AND b.booking_time = '18:00'  -- на 18:00
      AND b.status = 'активна'  -- активную
)
ORDER BY t.capacity;  -- сортировка по вместимости

-- 5. Средняя вместимость столиков по типам
SELECT table_type, AVG(capacity) AS avg_capacity, COUNT(*) AS tables_count  -- тип, средняя вместимость, количество
FROM restaurant.tables  -- таблица столиков
GROUP BY table_type  -- группировка по типу
ORDER BY avg_capacity DESC;  -- сортировка по средней вместимости

-- 6. Брони на ближайшие 7 дней с указанием зала
SELECT 
    b.booking_number,  -- номер брони
    b.booking_date,  -- дата брони
    h.name AS hall_name,  -- название зала
    t.table_number,  -- номер столика
    g.last_name AS guest_last_name  -- фамилия гостя
FROM restaurant.bookings b  -- таблица броней
JOIN restaurant.tables t ON b.table_id = t.table_id  -- присоединяем столики
JOIN restaurant.halls h ON t.hall_id = h.hall_id  -- присоединяем залы
JOIN restaurant.guests g ON b.guest_id = g.guest_id  -- присоединяем гостей
WHERE b.booking_date BETWEEN CURRENT_DATE AND CURRENT_DATE + 7  -- брони на ближайшие 7 дней
ORDER BY b.booking_date;  -- сортировка по дате

-- 7. Отчёт по загрузке залов (из VIEW)
SELECT * FROM restaurant.v_hall_load ORDER BY hall_id, booking_date;  -- читаем представление