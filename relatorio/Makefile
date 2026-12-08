# Compila o relatorio (duas passadas para sumario e referencias).
relatorio.pdf: relatorio.tex equipe.tex
	pdflatex -interaction=nonstopmode relatorio.tex >/dev/null
	pdflatex -interaction=nonstopmode relatorio.tex >/dev/null
	@echo "ok: relatorio.pdf"

limpar:
	rm -f *.aux *.log *.out *.toc
