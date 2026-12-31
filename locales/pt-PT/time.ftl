# SPDX-FileCopyrightText: 2026 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### Times and dates, put together in src/usage.rs and src/i18n/dates.rs.

## How long ago, or until

time-just-now = agora mesmo
time-minutes-ago = { $count ->
    [one] há { $count } minuto
   *[other] há { $count } minutos
}
time-hours-ago = { $count ->
    [one] há { $count } hora
   *[other] há { $count } horas
}
time-days-ago = { $count ->
    [one] há { $count } dia
   *[other] há { $count } dias
}
time-minutes-later = { $count ->
    [one] dentro de { $count } minuto
   *[other] dentro de { $count } minutos
}
time-hours-later = { $count ->
    [one] dentro de { $count } hora
   *[other] dentro de { $count } horas
}
time-days-later = { $count ->
    [one] dentro de { $count } dia
   *[other] dentro de { $count } dias
}
time-today = hoje
time-yesterday = ontem
time-two-days-ago = anteontem
time-tomorrow = amanhã
time-in-two-days = depois de amanhã

## How long something has taken so far, in little room

time-seconds = { $count } s
time-minutes = { $count } min
time-hours = { $count } h
time-hours-minutes = { $hours } h { $minutes } min
time-days = { $count ->
    [one] { $count } dia
   *[other] { $count } dias
}

## Dates

time-months = jan. fev. mar. abr. mai. jun. jul. ago. set. out. nov. dez.
time-weekdays = dom. seg. ter. qua. qui. sex. sáb.
time-month-day = { $day } de { $month }
time-year-month = { $month } de { $year }
time-year-month-day = { $day } de { $month } de { $year }
time-year-month-day-weekday = { $weekday }, { $day } de { $month } de { $year }
time-month-day-figures = { $day }/{ $month }
time-year-month-day-figures = { $day }/{ $month }/{ $year }
time-date-time = { $date }, { $time }
