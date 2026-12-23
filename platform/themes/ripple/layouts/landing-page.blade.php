<!DOCTYPE html>
<html lang="{{ app()->getLocale() }}">
<head>
    <meta charset="utf-8">
    <meta http-equiv="X-UA-Compatible" content="IE=edge">
    <meta name="viewport" content="width=device-width, initial-scale=1, minimum-scale=1, maximum-scale=5, user-scalable=1"/>
    <title>{{ theme_option('site_title', config('app.name', 'Landing Page')) }}</title>
    <meta name="description" content="{{ theme_option('site_description', '') }}">
    @php
        $ldpCssUrl = asset('themes/ripple/css/landing-page.css');
        $ldpJsUrl  = asset('themes/ripple/js/landing-page.js');
    @endphp
    <link rel="stylesheet" href="{{ $ldpCssUrl }}">
</head>
<body @if (BaseHelper::isRtlEnabled()) dir="rtl" @endif>

<div class="landing-page-wrapper">
    {{-- Landing page sections will be added here --}}
</div>

<script src="{{ $ldpJsUrl }}"></script>
</body>
</html>
