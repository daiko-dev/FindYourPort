import { mount } from 'svelte';
import './app.css';
import MainView from './components/MainView.svelte';

mount(MainView, { target: document.getElementById('app')! });
