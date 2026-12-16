--description: 唐门普通弟子 竹海三关出口
--author: yuanlan	
--date: 2003/3/10
-- Update: Dan_Deng(2003-08-13)

Include("\\script\\global\\repute_head.lua")
-- T2-hub: cắt Include findnpctask (hook sự kiện allbrother_0801_* chưa cài)
function main()
-- T2-hub: cắt khối hook allbrother_0801_* ở đầu main (giữ thoại gốc bên dưới)
	UTask_tm = GetTask(2);
	Uworld37 = GetByte(GetTask(37),1)
	if (Uworld37 == 80) then			--入门任务
		if (HaveItem(33) == 1) and (HaveItem(34) == 1) and (HaveItem(35) == 1) then
			Uworld37_prise()
		else
			Talk(1,"","Bạn phải lấy được 3 cây trúc xanh, trắng, tím qua ải mới được!")
		end
	elseif (Uworld37 < 80) then						--尚未入门
		Talk(1,"","Muốn qua Trúc Hải Tam Quan, phải lấy được 3 cây gậy trúc màu xanh, trắng, tím.")
--	elseif (GetFaction() == "唐门") then			--已经入门，尚未出师
--		Talk(1,"","唐门庄丁：大家都是同门兄弟，你不必再闯这里面的竹海三关了！")
	elseif (UTask_tm >= 70*256) and (GetFaction() ~= "唐门") then						--已经出师
		Talk(1,"","ám khí và cạm bẫy của Bổn môn độc bá thiên hạ, người trên giang hồ không ai dám xem thường chúng ta. Sau này hành tẩu giang hồ không được làm mất uy phong bổn môn! ")
	else
		Talk(1,"","Trúc hải nguy hiểm, phải hết sức cẩn thận!")
	end
end;

function Uworld37_prise()
	Talk(1,"","Ngươi đã thuận lợi qua ải, trở thành Đệ tử ký danh của bổn môn! ")
	DelItem(33)
	DelItem(34)
	DelItem(35)
	UTask_world37 = SetByte(GetTask(37),1,127)
	i = ReturnRepute(25,19,4)		-- 缺省声望，最大无损耗等级，每级递减率
	SetTask(37,UTask_world37)
	if AddRepute then AddRepute(i) end		-- 加声望
	Msg2Player("Mang 3 cây trúc đến Trúc Hải Tam Quan xuất khẩu giao cho phòng nghị sự Đường môn, hoàn thành nhiệm vụ Ký Danh đệ tử. Trở thành Đường môn Ký Danh đệ tử, thanh thế tăng lên"..i.."điểm.")
	AddNote("Tại lối ra của Trúc Hải Tam Quan, giao 3 cây tre cho Đường Môn tráng đinh, hoàn thành nhiệm vụ ký danh đệ tử. ")
end;
