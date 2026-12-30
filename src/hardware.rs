use serde::{Deserialize, Serialize};
use sysinfo::System;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub total_ram_gb: f32,
    pub available_ram_gb: f32,
    pub gpu_name: String,
    pub gpu_backend: String,
    pub estimated_vram_gb: f32,
    pub has_avx2: bool,
    pub tier_label: String,
    pub recommended_whisper: String,
    pub recommended_whisper_size: String,
    pub recommended_translator: String,
    pub recommended_translator_size: String,
    pub reasoning: String,
}

impl HardwareProfile {
    pub fn detect() -> Self {
        let mut sys = System::new_all();
        sys.refresh_memory();
        sys.refresh_cpu_all();

        let cpu_cores = sys.cpus().len().max(1);
        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| std::env::consts::ARCH.to_string());

        let total_ram_gb = (sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0)) as f32;
        let available_ram_gb = (sys.available_memory() as f64 / (1024.0 * 1024.0 * 1024.0)) as f32;

        let has_avx2 = detect_avx2();
        let (gpu_name, gpu_backend, estimated_vram_gb) = detect_gpu(total_ram_gb);

        let rec = recommend_models(total_ram_gb, available_ram_gb, estimated_vram_gb, cpu_cores, &gpu_backend);

        Self {
            cpu_brand,
            cpu_cores,
            total_ram_gb,
            available_ram_gb,
            gpu_name,
            gpu_backend,
            estimated_vram_gb,
            has_avx2,
            tier_label: rec.tier_label,
            recommended_whisper: rec.whisper,
            recommended_whisper_size: rec.whisper_size,
            recommended_translator: rec.translator,
            recommended_translator_size: rec.translator_size,
            reasoning: rec.reasoning,
        }
    }

    pub fn summary_line(&self) -> String {
        format!(
            "{} ({} núcleos) • {:.1} GB RAM • {} [{}]",
            self.cpu_brand, self.cpu_cores, self.total_ram_gb, self.gpu_name, self.gpu_backend
        )
    }
}

struct Recommendation {
    tier_label: String,
    whisper: String,
    whisper_size: String,
    translator: String,
    translator_size: String,
    reasoning: String,
}

fn recommend_models(
    total_ram_gb: f32,
    available_ram_gb: f32,
    vram_gb: f32,
    cores: usize,
    gpu_backend: &str,
) -> Recommendation {
    let gpu_ready = !gpu_backend.eq_ignore_ascii_case("CPU") && vram_gb >= 4.0;
    if gpu_ready && total_ram_gb >= 15.0 && available_ram_gb >= 4.5 {
        Recommendation {
            tier_label: "Ultra (GPU + LLM Quantizado)".into(),
            whisper: "large-v3-turbo (q5_0)".into(),
            whisper_size: "547 MB".into(),
            translator: "TranslateGemma-4B (Q4_K_M wgpu)".into(),
            translator_size: "2.4 GB".into(),
            reasoning: "Hardware com VRAM e RAM folgadas para transcrição de alta precisão e tradução idiomática local.".into(),
        }
    } else if total_ram_gb >= 11.5 && cores >= 6 {
        Recommendation {
            tier_label: "Balanceado (Qualidade / Velocidade)".into(),
            whisper: "small (q5_1)".into(),
            whisper_size: "181 MB".into(),
            translator: if vram_gb >= 3.5 && !gpu_backend.eq_ignore_ascii_case("CPU") {
                "TranslateGemma-4B (Q4_K_M wgpu)".into()
            } else {
                "NLLB-200 600M (INT8 CPU)".into()
            },
            translator_size: if vram_gb >= 3.5 && !gpu_backend.eq_ignore_ascii_case("CPU") {
                "2.4 GB".into()
            } else {
                "616 MB".into()
            },
            reasoning: "Ótimo equilíbrio entre precisão de filmes/séries e uso moderado de memória.".into(),
        }
    } else if total_ram_gb >= 6.0 {
        Recommendation {
            tier_label: "Leve (CPU Quantizado)".into(),
            whisper: "base (q5_1)".into(),
            whisper_size: "57 MB".into(),
            translator: "NLLB-200 600M (INT8 CPU)".into(),
            translator_size: "616 MB".into(),
            reasoning: "Perfil otimizado para notebooks ou PCs com menos RAM sem travar a reprodução.".into(),
        }
    } else {
        Recommendation {
            tier_label: "Econômico (Mínimo RAM)".into(),
            whisper: "tiny (q5_1)".into(),
            whisper_size: "31 MB".into(),
            translator: "NLLB-200 600M (INT8 CPU)".into(),
            translator_size: "616 MB".into(),
            reasoning: "Prioriza fluidez total e baixo consumo de memória em hardware modesto.".into(),
        }
    }
}

fn detect_avx2() -> bool {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        return std::arch::is_x86_feature_detected!("avx2");
    }
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    {
        false
    }
}

fn detect_gpu(total_ram_gb: f32) -> (String, String, f32) {
    #[cfg(feature = "gpu-probe")]
    {
        let instance = wgpu::Instance::default();
        if let Some(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })) {
            let info = adapter.get_info();
            let backend = format!("{:?}", info.backend);
            let vram = match info.device_type {
                wgpu::DeviceType::DiscreteGpu => (total_ram_gb * 0.5).clamp(4.0, 24.0),
                wgpu::DeviceType::IntegratedGpu => (total_ram_gb * 0.25).clamp(1.5, 6.0),
                _ => 0.0,
            };
            return (info.name, backend, vram);
        }
    }

    #[cfg(target_os = "windows")]
    {
        return ("GPU DirectX 12 / Vulkan (auto)".into(), "DX12/Vulkan".into(), (total_ram_gb * 0.35).clamp(2.0, 8.0));
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = total_ram_gb;
        ("Adaptador GPU não sondado (compile com --features gpu-probe)".into(), "CPU".into(), 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_appropriate_tier_for_hardware() {
        let ultra = recommend_models(32.0, 20.0, 8.0, 12, "Vulkan");
        assert!(ultra.whisper.contains("large-v3-turbo"));
        assert!(ultra.translator.contains("TranslateGemma"));

        let eco = recommend_models(4.0, 2.0, 0.0, 4, "CPU");
        assert!(eco.whisper.contains("tiny"));
        assert!(eco.translator.contains("NLLB"));
    }
}
