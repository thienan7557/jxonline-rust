-- 少林 路人NPC 知客僧 入门任务
-- by：Dan_Deng(2003-08-01)

Include("\\script\\global\\repute_head.lua")

function main()
	UTask_sl = GetTask(7)
	Uworld38 = GetByte(GetTask(38),2)
	if (Uworld38 == 20) and (HaveItem(219) == 1) then		-- 任务完成(证明书信)
		Talk(1,"enroll_prise","Thì ra là giấy tờ tùy thân của huynh ấy, thôi cũng được.")
	elseif (Uworld38 == 0) and (GetLevel() >=10) and (GetFaction() ~= "少林派") then		--入门任务
		Say("Đệ tử bổn môn cần phải có đủ bốn điều kiện, phân biệt là: Anh dũng gan dạ, hạo nhiên chánh khí, kiên nhẫn bất khuất và vô tư vô ngã. Ngươi muốn làm ký danh đệ tử của bổn phái cần phải có những điều kiện này, ngươi tiếp nhận khảo nghiệm không?",2,"Tuân lệnh!/enroll_get_yes","Không, ta chỉ đến tham quan. /enroll_get_no")
	elseif (GetFaction() == "少林派") then
		Talk(1,"","Sư đệ cần phải chú ý bảo vệ sự trang nghiêm của bổn tự, không được chạy nhảy lung tung, la lối om sòm.")
	else							-- 常规对话
		if (GetSex() == 0) then
			Talk(1,"","Thí chủ đừng nên mang theo binh khí vào tự.")
		else
			Talk(1,"","Nữ khách không được vào trong tự.")
		end
	end
end;

function enroll_get_yes()
	Talk(1, "", "Được! Ngươi hãy hạ sơn du ngoạn, hội đủ bốn điều kiện xong rồi mới trở lại đây ta sẽ nói tiếp.")
	Uworld38 = SetByte(GetTask(38),2,10)
	SetTask(38,Uworld38)
	AddNote("Chứng minh cho Tri Khách Tăng có các phẩm chất: Xích đảm trung tâm, hạo nhiên chính khí, kiên nhẫn bất bạt và vô tư vô ngã. ")
	Msg2Player("Chứng minh cho Tri Khách Tăng có các phẩm chất: Xích đảm trung tâm, hạo nhiên chính khí, kiên nhẫn bất bạt và vô tư vô ngã. ")
end;

function enroll_get_no()
end;

function enroll_prise()
	Talk(1,"","Xem ra ngươi đã hội đủ bốn phẩm chất đó! Chúc mừng ngươi, từ này về sau người đã trở thành đệ tử ký danh của bổn phái rồi!")
	DelItem(219)
	i = ReturnRepute(12,29,2)		-- 缺省声望，最大无损耗等级，每级递减
	AddRepute(i)
	Uworld38 = SetByte(GetTask(38),2,127)
	SetTask(38,Uworld38)
	Msg2Player("Hoàn thành nhiệm vụ ký danh đệ tử của Thiếu Lâm phái, trở thành đệ tử Thiếu Lâm, danh vọng tăng lên. "..i.."điểm.")
	AddNote("Hoàn thành nhiệm vụ ký danh đệ tử của Thiếu Lâm phái, trở thành đệ tử Thiếu Lâm. ")
end;
