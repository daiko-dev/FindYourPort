import { mount } from 'svelte';
import './app.css';
import CompactView from './components/CompactView.svelte';

mount(CompactView, { target: document.getElementById('compact-app')! });
