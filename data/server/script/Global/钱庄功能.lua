function main_proc()
	if (GetSex() == 0) then
		Say("Ông chủ tiền trang:  Vị thiếu hiệp kia cần lão phu giúp gì ? ", 1, "Ta chỉ ghé qua thôi./no")
	else
		Say("Ông chủ tiền trang:  Vị cô nương kia cần lão phu giúp gì ? ", 1, "Ta chỉ ghé qua thôi./no")
	end
end

function no()
end
