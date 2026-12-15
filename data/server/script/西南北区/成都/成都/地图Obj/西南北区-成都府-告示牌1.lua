--西南北区 成都府 衙门门口告示牌1
-- Update: Dan_Deng(2004-02-27) 重新设计任务(成都杀野猪)
-- 可重复任务（重复周期：现实时间1天）

function main(sel)
	Uworld11 = GetTask(11)
	Udate = tonumber(os.date("%Y%m%d"))						-- 需要转换成数值才能直接进行比较
	if (GetSex() == 0) then			-- 男女内容不同
		sexstr = "Tráng sĩ "
	else
		sexstr = "Nữ hiệp"
	end

	if (Uworld11 == 0) or ((Uworld11 > 255) and (Uworld11 < Udate)) then		-- 可以接任务
		Say("Thông cáo: Gần đây các vùng ngoại ô bị heo rừng quấy nhiễu, phá hoại mùa màng, thật là phiền phức, đã treo giải 500 lạng bạc để tìm dũng sĩ diệt bầy heo rừng này. Hễ giết được bọn chúng thì đến nha môn lãnh thưởng.",2,"Bảng niêm yết /W11_get","Không màng /no")
	elseif (Uworld11 <= 255) then		-- 任务进行中
		Talk(1,"","Nha dịch phủ Thành Đô: "..sexstr..GetName().."Nhiều hiệp sĩ hăng hái vì dân trừ hoạ, đem lại sự yên bình cho dân chúng, chuẩn bị đón những tráng sĩ chiến thắng trở về. ")
	else				-- 未到重复时间
		Talk(1,"","Nha dịch phủ Thành Đô: "..sexstr..GetName().."Vì dân trừ họa, ai diệt được mối hoạ heo rừng ở 4 vùng, bổn phủ thưởng ngay 500 lạng và biểu dương hành động nghĩa hiệp. Bố cáo. ")
	end
end;

function W11_get()
	Talk(1,"","Bạn giật lấy bản thông cáo, quyết tâm trừ hại giúp bá tánh!")
	SetTask(11,1)
end

function no()
end
