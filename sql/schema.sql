CREATE SCHEMA IF NOT EXISTS restaurant;  -- создаём схему restaurant, если её ещё нет

-- 1. Залы
CREATE TABLE restaurant.halls (  -- таблица залов
    hall_id integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,  -- ID зала: автономер, первичный ключ
    name text NOT NULL UNIQUE,  -- название зала: обязательно и уникально
    capacity integer NOT NULL CHECK (capacity > 0),  -- вместимость: обязательна и > 0
    description text  -- описание: необязательно
);

-- 2. Столики
CREATE TABLE restaurant.tables (  -- таблица столиков
    table_id integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,  -- ID столика: автономер, PK
    hall_id integer NOT NULL,  -- ID зала: обязателен (связь добавим ниже)
    table_number integer NOT NULL CHECK (table_number > 0),  -- номер столика в зале: > 0
    capacity integer NOT NULL CHECK (capacity > 0),  -- вместимость столика: > 0
    table_type text NOT NULL CHECK (table_type IN ('VIP', 'у окна', 'обычный')),  -- тип: только из списка
    status text NOT NULL DEFAULT 'свободен' CHECK (status IN ('свободен', 'занят', 'резерв')),  -- статус: по умолчанию свободен
    CONSTRAINT uq_hall_table_number UNIQUE (hall_id, table_number)  -- Б7: номер уникален в пределах зала
);

-- 3. Гости
CREATE TABLE restaurant.guests (  -- таблица гостей
    guest_id integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,  -- ID гостя: автономер, PK
    last_name text NOT NULL,  -- фамилия: обязательна
    first_name text NOT NULL,  -- имя: обязательно
    middle_name text,  -- отчество: необязательно
    phone text NOT NULL UNIQUE,  -- телефон: обязателен и уникален
    email text UNIQUE,  -- email: необязателен, но если есть — уникален
    registered_at date NOT NULL DEFAULT CURRENT_DATE  -- дата регистрации: по умолчанию сегодня
);

-- 4. Сотрудники
CREATE TABLE restaurant.employees (  -- таблица сотрудников
    employee_id integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,  -- ID сотрудника: автономер, PK
    tab_number text NOT NULL UNIQUE,  -- Б8: табельный номер уникален
    last_name text NOT NULL,  -- фамилия: обязательна
    first_name text NOT NULL,  -- имя: обязательно
    middle_name text,  -- отчество: необязательно
    position text NOT NULL CHECK (position IN ('официант', 'администратор')),  -- должность: только из списка
    hall_id integer,  -- зал: может быть NULL (для администратора)
    phone text NOT NULL,  -- телефон: обязателен
    CONSTRAINT chk_waiter_has_hall CHECK (position = 'администратор' OR hall_id IS NOT NULL)  -- Б9: у официанта зал обязателен
);

-- 5. Бронирования
CREATE TABLE restaurant.bookings (  -- таблица броней
    booking_id integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,  -- ID брони: автономер, PK
    booking_number text NOT NULL UNIQUE,  -- Б6: номер брони уникален
    booking_date date NOT NULL,  -- дата брони: обязательна
    booking_time time NOT NULL,  -- время брони: обязательно
    guest_count integer NOT NULL CHECK (guest_count > 0),  -- количество гостей: > 0
    status text NOT NULL DEFAULT 'активна' CHECK (status IN ('активна', 'завершена', 'отменена')),  -- статус: по умолчанию активна
    created_at date NOT NULL DEFAULT CURRENT_DATE,  -- дата создания: по умолчанию сегодня
    guest_id integer NOT NULL,  -- ID гостя: обязателен (FK ниже)
    table_id integer NOT NULL,  -- ID столика: обязателен (FK ниже)
    waiter_id integer NOT NULL,  -- ID официанта: обязателен (FK ниже)
    CONSTRAINT chk_booking_working_hours CHECK (booking_time BETWEEN '10:00' AND '23:00')  -- Б4: время в рабочих часах
);

-- Внешние ключи

ALTER TABLE restaurant.tables  -- добавляем ограничение в таблицу столиков
    ADD CONSTRAINT fk_tables_hall FOREIGN KEY (hall_id) REFERENCES restaurant.halls(hall_id) ON DELETE RESTRICT;  -- столик ссылается на зал; удалить зал со столиками нельзя

ALTER TABLE restaurant.employees  -- ограничение в таблицу сотрудников
    ADD CONSTRAINT fk_employees_hall FOREIGN KEY (hall_id) REFERENCES restaurant.halls(hall_id) ON DELETE RESTRICT;  -- сотрудник ссылается на зал; нельзя удалить зал с сотрудниками

ALTER TABLE restaurant.bookings  -- ограничение в таблицу броней
    ADD CONSTRAINT fk_bookings_guest FOREIGN KEY (guest_id) REFERENCES restaurant.guests(guest_id) ON DELETE RESTRICT;  -- бронь ссылается на гостя; гостя с бронью удалить нельзя

ALTER TABLE restaurant.bookings  -- ограничение в таблицу броней
    ADD CONSTRAINT fk_bookings_table FOREIGN KEY (table_id) REFERENCES restaurant.tables(table_id) ON DELETE RESTRICT;  -- бронь ссылается на столик

ALTER TABLE restaurant.bookings  -- ограничение в таблицу броней
    ADD CONSTRAINT fk_bookings_waiter FOREIGN KEY (waiter_id) REFERENCES restaurant.employees(employee_id) ON DELETE RESTRICT;  -- бронь ссылается на официанта

-- Б1: частичный уникальный индекс

CREATE UNIQUE INDEX idx_unique_active_booking  -- создаём уникальный индекс
    ON restaurant.bookings (table_id, booking_date, booking_time)  -- по столику, дате и времени
    WHERE status = 'активна';  -- только для активных броней: нельзя занять один столик дважды на то же время

-- Индексы производительности

CREATE INDEX idx_bookings_search ON restaurant.bookings (booking_date, booking_time, table_id) WHERE status = 'активна';  -- ускоряет поиск свободных столиков на дату/время

CREATE INDEX idx_tables_capacity ON restaurant.tables (capacity, hall_id);  -- ускоряет поиск столиков по вместимости

CREATE INDEX idx_bookings_guest ON restaurant.bookings (guest_id, status);  -- ускоряет просмотр броней конкретного гостя

CREATE INDEX idx_bookings_waiter_date ON restaurant.bookings (waiter_id, booking_date);  -- ускоряет просмотр броней официанта на дату

CREATE INDEX idx_bookings_date_status ON restaurant.bookings (booking_date, status);  -- ускоряет отчёты по загрузке за период

-- Триггер Б3: дата не в прошлом

CREATE OR REPLACE FUNCTION restaurant.check_booking_date_not_past()  -- функция-триггер
RETURNS TRIGGER AS $$  -- возвращает тип TRIGGER
BEGIN  -- начало тела функции
    IF NEW.booking_date < CURRENT_DATE THEN  -- если дата брони раньше сегодняшней
        RAISE EXCEPTION 'Дата брони (%) не может быть в прошлом (сегодня %)', NEW.booking_date, CURRENT_DATE;  -- выдаём ошибку с текстом
    END IF;  -- конец условия
    RETURN NEW;  -- если всё ок — разрешаем операцию
END;  -- конец тела функции
$$ LANGUAGE plpgsql;  -- язык функции — PL/pgSQL

CREATE TRIGGER trg_booking_date_not_past  -- создаём триггер
BEFORE INSERT OR UPDATE ON restaurant.bookings  -- срабатывает ДО вставки/обновления в bookings
FOR EACH ROW EXECUTE FUNCTION restaurant.check_booking_date_not_past();  -- для каждой строки вызываем функцию

-- Триггер Б2: вместимость столика

CREATE OR REPLACE FUNCTION restaurant.check_booking_capacity()  -- функция-триггер
RETURNS TRIGGER AS $$  -- тип TRIGGER
DECLARE  -- объявляем локальные переменные
    table_cap integer;  -- сюда положим вместимость столика
BEGIN  -- начало тела функции
    SELECT capacity INTO table_cap FROM restaurant.tables WHERE table_id = NEW.table_id;  -- берём вместимость нужного столика
    IF NEW.guest_count > table_cap THEN  -- если гостей больше вместимости
        RAISE EXCEPTION 'Количество гостей (%) превышает вместимость столика (%)', NEW.guest_count, table_cap;  -- ошибка
    END IF;  -- конец условия
    RETURN NEW;  -- разрешаем операцию
END;  -- конец тела
$$ LANGUAGE plpgsql;  -- язык PL/pgSQL

CREATE TRIGGER trg_booking_capacity  -- создаём триггер
BEFORE INSERT OR UPDATE ON restaurant.bookings  -- до вставки/обновления
FOR EACH ROW EXECUTE FUNCTION restaurant.check_booking_capacity();  -- для каждой строки

-- Триггер Б5: лимит 3 активных броней

CREATE OR REPLACE FUNCTION restaurant.check_active_bookings_limit()  -- функция-триггер
RETURNS TRIGGER AS $$  -- тип TRIGGER
DECLARE  -- объявляем переменные
    active_count integer;  -- число активных броней гостя
BEGIN  -- начало тела
    SELECT COUNT(*) INTO active_count  -- считаем количество активных броней
    FROM restaurant.bookings  -- в таблице броней
    WHERE guest_id = NEW.guest_id AND status = 'активна'  -- для этого гостя и статуса активна
      AND booking_id <> COALESCE(NEW.booking_id, 0);  -- исключая саму изменяемую бронь

    IF NEW.status = 'активна' AND active_count >= 3 THEN  -- если бронь активна и активных уже >= 3
        RAISE EXCEPTION 'У гостя уже % активных броней. Лимит: 3', active_count;  -- ошибка
    END IF;  -- конец условия
    RETURN NEW;  -- разрешаем операцию
END;  -- конец тела
$$ LANGUAGE plpgsql;  -- язык PL/pgSQL

CREATE TRIGGER trg_active_bookings_limit  -- создаём триггер
BEFORE INSERT OR UPDATE ON restaurant.bookings  -- до вставки/обновления
FOR EACH ROW EXECUTE FUNCTION restaurant.check_active_bookings_limit();  -- для каждой строки

-- Представление для отчёта по загрузке

CREATE OR REPLACE VIEW restaurant.v_hall_load AS  -- создаём (или заменяем) виртуальную таблицу-отчёт
SELECT  -- выбираем столбцы
    h.hall_id, h.name AS hall_name, b.booking_date,  -- ID зала, название, дата брони
    COUNT(b.booking_id) AS bookings_count,  -- количество броней
    SUM(b.guest_count) AS total_guests  -- общее число гостей
FROM restaurant.halls h  -- берём залы (алиас h)
LEFT JOIN restaurant.tables t ON t.hall_id = h.hall_id  -- присоединяем столики, сохраняя все залы
LEFT JOIN restaurant.bookings b ON b.table_id = t.table_id  -- присоединяем брони к столикам
    AND b.status IN ('активна', 'завершена')  -- учитываем только активные и завершённые
GROUP BY h.hall_id, h.name, b.booking_date;  -- группируем по залу и дате