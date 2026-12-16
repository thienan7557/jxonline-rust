--description: 唐门普通弟子 竹海三关入口
--author: yuanlan	
--date: 2003/3/7
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-13)
-- T2-hub: cắt Include findnpctask (hook sự kiện allbrother_0801_* chưa cài)
function main()
-- T2-hub: cắt khối hook allbrother_0801_* ở đầu main (giữ thoại gốc bên dưới)
	UTask_tm = GetTask(2)
	UTask_wu = GetTask(10)
	Uworld37 = GetByte(GetTask(37),1)
	if (Uworld37 == 0) and (GetLevel() >=10) and (GetFaction() ~= "唐门") then		--入门任务启动
		Say("Muốn trở thành Đệ tử Kí danh bổn môn phải thông qua <color=Red>Trúc Hải Tam Quan<color>, ngươi muốn thử không?", 2, "Xông trận /enroll_get_yes", "Không xông /no")
	elseif (Uworld37 > 0) and (Uworld37 < 20) then			--任务中
		Talk(1,"","Muốn lấy được <color=Red>gậy trúc màu xanh<color> phải đánh bại <color=Red>Đại Mã hầu<color> trong ải thứ nhất.")
--，想得到<color=Red>白色竹杖<color>你必须去第二关找一个<color=Red>庄丁<color>，最后一柄<color=Red>紫色竹杖<color>在第三关的<color=Red>庄丁<color>手上。得到三柄竹杖后交给<color=Red>出口的庄丁<color>，才能算是过关。
--	elseif (GetFaction() == "唐门") then			--已经入门，尚未出师
--		Talk(1,"","唐门庄丁：大家都是同门兄弟，你不必再闯这里面的竹海三关了！")
	elseif (UTask_tm >= 70*256) then						--已经出师
		Talk(1,"","ám khí và cạm bẫy của Bổn môn độc bá thiên hạ, người trên giang hồ không ai dám xem thường chúng ta. Sau này hành tẩu giang hồ không được làm mất uy phong bổn môn! ")
	else
		Talk(1,"","Bổn môn không hoan nghênh người lạ tự ý ra vào.")
	end
end;

function enroll_get_yes()
	Talk(2, "", "Lấy được 3 cây <color=Red>gậy trúc xanh, trắng, tím<color> trong <color=Red>Trúc Hải Tam Quan<color> đưa cho đồng môn ở lối ra, coi như qua ải.", "Muốn lấy được<color=Red>gậy trúc màu xanh<color> phải đánh bại <color=Red>Đại Mã hầu<color> trong ải thứ nhất, <color=Red>gậy trúc màu trắng<color> phải qua ải thứ hai tìm <color=Red>Tráng Đinh<color>, <color=Red>Gậy trúc màu tím<color> ở trong tay của <color=Red>Tráng Đinh<color> ở ải thứ ba.")
	Uworld37 = SetByte(GetTask(37),1,20)
	SetTask(37,Uworld37)
	AddNote("Đến Trúc Hải Tam quan, gặp Đường Môn tráng đinh, nhận nhiệm vụ <color=red>Ký Danh Đệ Tử<color>, vượt qua Trúc Hải Tam Quan để lấy 3 cây gậy tre màu xanh, trắng, tím. ")
--	AddNote("到唐门记名弟子任务：闯过竹海三关并得到青、白、紫三柄竹杖。")
end;

function no()
end;
