const sectionLinks = Array.from(document.querySelectorAll('.nav-links a[href^="#"]'));
const observedSections = sectionLinks
  .map((link) => document.getElementById(link.getAttribute("href").slice(1)))
  .filter(Boolean);

if (observedSections.length && "IntersectionObserver" in window) {
  const sectionObserver = new IntersectionObserver(
    (entries) => {
      const current = entries
        .filter((entry) => entry.isIntersecting)
        .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top)[0];

      if (!current) {
        return;
      }

      sectionLinks.forEach((link) => {
        const active = link.getAttribute("href") === `#${current.target.id}`;
        link.classList.toggle("is-active", active);
        if (active) {
          link.setAttribute("aria-current", "location");
        } else {
          link.removeAttribute("aria-current");
        }
      });
    },
    { rootMargin: "-18% 0px -68% 0px", threshold: 0 },
  );

  observedSections.forEach((section) => sectionObserver.observe(section));
}

const projectSlideshow = document.querySelector(".project-slideshow");

document.querySelectorAll(".technology-marquee-track").forEach((track) => {
  const group = track.querySelector(".technology-marquee-group");

  if (!group || track.dataset.duplicated === "true") {
    return;
  }

  const duplicate = group.cloneNode(true);
  duplicate.setAttribute("aria-hidden", "true");
  track.append(duplicate);
  track.dataset.duplicated = "true";
});

if (projectSlideshow) {
  const slides = Array.from(projectSlideshow.querySelectorAll(".project-slide"));
  const dots = Array.from(projectSlideshow.querySelectorAll(".project-slide-dot"));
  const controls = Array.from(projectSlideshow.querySelectorAll("[data-slide-step]"));
  const status = projectSlideshow.querySelector(".project-slide-status");
  const summary = projectSlideshow.querySelector(".project-slide-summary");
  const stage = projectSlideshow.querySelector(".project-slide-stage");
  let activeIndex = 0;
  let touchStartX = null;

  const showSlide = (index) => {
    activeIndex = (index + slides.length) % slides.length;

    slides.forEach((slide, slideIndex) => {
      const active = slideIndex === activeIndex;
      slide.classList.toggle("is-active", active);
      slide.setAttribute("aria-hidden", String(!active));
    });

    dots.forEach((dot, dotIndex) => {
      if (dotIndex === activeIndex) {
        dot.setAttribute("aria-current", "true");
      } else {
        dot.removeAttribute("aria-current");
      }
    });

    status.textContent = `${activeIndex + 1} of ${slides.length} — ${slides[activeIndex].dataset.caption}`;
    summary.textContent = slides[activeIndex].dataset.summary;
  };

  controls.forEach((control) => {
    control.addEventListener("click", () => {
      showSlide(activeIndex + Number(control.dataset.slideStep));
    });
  });

  dots.forEach((dot, index) => {
    dot.addEventListener("click", () => showSlide(index));
  });

  projectSlideshow.addEventListener("keydown", (event) => {
    if (event.key === "ArrowLeft") {
      event.preventDefault();
      showSlide(activeIndex - 1);
    } else if (event.key === "ArrowRight") {
      event.preventDefault();
      showSlide(activeIndex + 1);
    }
  });

  stage.addEventListener(
    "touchstart",
    (event) => {
      touchStartX = event.changedTouches[0].clientX;
    },
    { passive: true },
  );

  stage.addEventListener(
    "touchend",
    (event) => {
      if (touchStartX === null) {
        return;
      }

      const distance = event.changedTouches[0].clientX - touchStartX;
      touchStartX = null;

      if (Math.abs(distance) >= 40) {
        showSlide(activeIndex + (distance < 0 ? 1 : -1));
      }
    },
    { passive: true },
  );
}

const contactForm = document.querySelector("#contact-form");

if (contactForm) {
  const statusEl = contactForm.querySelector(".contact-form-status");
  const submitBtn = contactForm.querySelector(".contact-submit");

  const setFieldErrors = (fields = {}) => {
    ["name", "email", "message"].forEach((fieldName) => {
      const errorEl = contactForm.querySelector(`[data-error-for="${fieldName}"]`);
      const wrapper = errorEl?.closest(".contact-field");
      const message = fields[fieldName] || "";

      if (errorEl) {
        errorEl.textContent = message;
      }
      if (wrapper) {
        wrapper.classList.toggle("is-invalid", Boolean(message));
      }
    });
  };

  contactForm.addEventListener("submit", async (event) => {
    event.preventDefault();
    setFieldErrors();

    if (statusEl) {
      statusEl.textContent = "";
      statusEl.classList.remove("is-success", "is-error");
    }
    if (submitBtn) {
      submitBtn.disabled = true;
    }

    const formData = new FormData(contactForm);
    const payload = {
      name: String(formData.get("name") ?? ""),
      email: String(formData.get("email") ?? ""),
      message: String(formData.get("message") ?? ""),
    };

    try {
      const response = await fetch("/api/contact", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });
      const data = await response.json();

      if (response.ok) {
        contactForm.reset();
        if (statusEl) {
          statusEl.textContent = data.message;
          statusEl.classList.add("is-success");
        }
      } else {
        if (data.fields) {
          setFieldErrors(data.fields);
        }
        if (statusEl) {
          statusEl.textContent = data.error || "Unable to send your message.";
          statusEl.classList.add("is-error");
        }
      }
    } catch {
      if (statusEl) {
        statusEl.textContent = "Network error while sending your message. Please try again.";
        statusEl.classList.add("is-error");
      }
    } finally {
      if (submitBtn) {
        submitBtn.disabled = false;
      }
    }
  });
}
