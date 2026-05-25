<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { onMount } from 'svelte';

  let allProviders: any[] = [];
  let activeProviders: any[] = [];
  let selectedToAdd: string = "";
  let customIp: string = ""; // Manuel IP için yeni değişken
  let isTesting = false;

  onMount(async () => {
    let rawList: any[] = await invoke('get_dns_list');
    allProviders = rawList;
    activeProviders = rawList.slice(0, 4).map(dns => ({ ...dns, ping: 9999, status: 'Waiting' }));
  });

  function addProvider() {
    if (!selectedToAdd) return;
    const provider = allProviders.find(p => p.name === selectedToAdd);
    
    if (provider && !activeProviders.some(p => p.name === provider.name)) {
      activeProviders = [...activeProviders, { ...provider, ping: 9999, status: 'Waiting' }];
    }
    selectedToAdd = ""; 
  }

// Manuel IP Ekleme Fonksiyonu ve Doğrulama (Akıllı Tespit Eklenmiş Hali)
  function addCustomProvider() {
    let ip = customIp.trim();
    if (!ip) return;

    // Sadece geçerli bir IPv4 formatı girildiğinden emin olmak için Regex kontrolü
    const ipv4Regex = /^(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$/;
    
    if (!ipv4Regex.test(ip)) {
      alert("Lütfen geçerli bir IPv4 adresi girin (Örn: 1.1.1.1 veya 8.8.8.8)");
      return;
    }

    // IP zaten test listesinde varsa hiçbir şey yapma
    if (activeProviders.some(p => p.ip_v4 === ip)) {
      customIp = "";
      return;
    }

    // GİRİLEN IP BİZİM ANA LİSTEMİZDE (JSON) VAR MI DİYE KONTROL ET
    const knownProvider = allProviders.find(p => p.ip_v4 === ip);

    if (knownProvider) {
      // Eğer ana listede bulduysa, "Custom DNS" yerine kendi gerçek adıyla ekle
      activeProviders = [...activeProviders, { ...knownProvider, ping: 9999, status: 'Waiting' }];
    } else {
      // Listede yoksa, tamamen bilinmeyen bir IP ise o zaman "Custom DNS" de
      activeProviders = [...activeProviders, { 
        name: "Custom DNS", 
        ip_v4: ip, 
        type: "Manual Entry", 
        ping: 9999, 
        status: 'Waiting' 
      }];
    }
    
    customIp = ""; // Kutuyu temizle
  }

  function removeProvider(name: string) {
    if (isTesting) return; 
    activeProviders = activeProviders.filter(p => p.name !== name);
  }

  async function testAll() {
    isTesting = true;
    
    for (let i = 0; i < activeProviders.length; i++) {
      activeProviders[i].status = 'Testing...';
      activeProviders = [...activeProviders]; 

      try {
        const ms: number = await invoke('test_dns_speed', { ip: activeProviders[i].ip_v4 });
        activeProviders[i].ping = ms;
        activeProviders[i].status = `${ms} ms`;
      } catch (e) {
        activeProviders[i].ping = 9999;
        activeProviders[i].status = 'Timeout';
      }
      activeProviders = [...activeProviders];
    }

    activeProviders.sort((a, b) => a.ping - b.ping);
    activeProviders = [...activeProviders];
    
    isTesting = false;
  }
</script>

<main class="container">
  <h1>Raw DNS Speed Test</h1>
  
  <div class="controls">
    <div class="input-group">
      <select bind:value={selectedToAdd} disabled={isTesting}>
        <option value="" disabled selected>Select a DNS Provider to add...</option>
        {#each allProviders as provider}
          <option value={provider.name}>{provider.name} ({provider.type})</option>
        {/each}
      </select>
      <button class="add-btn" on:click={addProvider} disabled={isTesting || !selectedToAdd}>Add</button>
    </div>

    <div class="input-group">
      <input type="text" bind:value={customIp} placeholder="Or enter manual IPv4 (e.g. 192.168.1.1)" disabled={isTesting} on:keydown={(e) => e.key === 'Enter' && addCustomProvider()} />
      <button class="add-btn" on:click={addCustomProvider} disabled={isTesting || !customIp}>Add Custom</button>
    </div>

    <button class="start-btn" on:click={testAll} disabled={isTesting || activeProviders.length === 0}>
      {isTesting ? 'Testing Network...' : 'Test Selected Providers'}
    </button>
  </div>

  <div class="list">
    {#if activeProviders.length === 0}
      <p class="empty-state">No DNS providers selected. Please add from the list above.</p>
    {/if}

    {#each activeProviders as dns, index}
      <div class="card">
        <div class="info">
          <h2><span>{index + 1}.</span> {dns.name}</h2>
          <p class="ip">{dns.ip_v4}</p>
          <p class="type">{dns.type}</p>
        </div>
        
        <div class="action-group">
          <div class="result {dns.ping < 50 ? 'fast' : dns.ping < 150 ? 'med' : 'slow'}">
            {dns.status}
          </div>
          <button class="remove-btn" on:click={() => removeProvider(dns.name)} disabled={isTesting} title="Remove Provider">
            ✕
          </button>
        </div>
      </div>
    {/each}
  </div>
</main>

<style>
  :global(body) {
    font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
    background-color: #1e1e24;
    color: #ffffff;
    margin: 0;
    padding: 20px;
  }
  .container {
    max-width: 800px;
    margin: 0 auto;
  }
  h1 {
    text-align: center;
    color: #00d2ff;
    margin-bottom: 30px;
  }
  .controls {
    display: flex;
    flex-direction: column;
    gap: 15px;
    background-color: #2b2b36;
    padding: 20px;
    border-radius: 10px;
    margin-bottom: 20px;
  }
  .input-group {
    display: flex;
    gap: 10px;
  }
  select, input[type="text"] {
    flex: 1;
    padding: 12px;
    background-color: #1e1e24;
    color: white;
    border: 1px solid #444;
    border-radius: 6px;
    font-size: 1rem;
    outline: none;
    transition: 0.2s;
  }
  select:focus, input[type="text"]:focus {
    border-color: #00d2ff;
  }
  input[type="text"]::placeholder {
    color: #666;
  }
  .add-btn {
    padding: 0 20px;
    background-color: #333;
    color: white;
    border: 1px solid #555;
    border-radius: 6px;
    cursor: pointer;
    font-weight: bold;
    transition: 0.2s;
    min-width: 120px;
  }
  .add-btn:hover:not(:disabled) {
    background-color: #444;
    border-color: #00d2ff;
  }
  .start-btn {
    display: block;
    width: 100%;
    padding: 15px;
    font-size: 1.1rem;
    font-weight: bold;
    background: linear-gradient(90deg, #00d2ff 0%, #3a7bd5 100%);
    color: white;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    transition: opacity 0.3s;
    margin-top: 5px;
  }
  .start-btn:disabled, .add-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .empty-state {
    text-align: center;
    color: #888;
    font-style: italic;
    margin-top: 30px;
  }
  .card {
    display: flex;
    justify-content: space-between;
    align-items: center;
    background-color: #2b2b36;
    padding: 15px 20px;
    margin-bottom: 10px;
    border-radius: 8px;
    border-left: 4px solid #3a7bd5;
    transition: transform 0.2s;
  }
  .card:hover {
    transform: translateX(5px);
  }
  .info h2 {
    margin: 0 0 5px 0;
    font-size: 1.2rem;
  }
  .info h2 span {
    color: #00d2ff;
  }
  .ip, .type {
    margin: 0;
    font-size: 0.9rem;
    color: #a0a0a0;
  }
  .action-group {
    display: flex;
    align-items: center;
    gap: 20px;
  }
  .result {
    font-size: 1.2rem;
    font-weight: bold;
    min-width: 90px;
    text-align: right;
  }
  .remove-btn {
    background: transparent;
    color: #ff4444;
    border: 1px solid transparent;
    font-size: 1.2rem;
    cursor: pointer;
    padding: 5px 10px;
    border-radius: 4px;
    transition: 0.2s;
  }
  .remove-btn:hover:not(:disabled) {
    background: #ff4444;
    color: white;
  }
  .remove-btn:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  .fast { color: #00ff88; }
  .med { color: #ffcc00; }
  .slow { color: #ff4444; }
</style>